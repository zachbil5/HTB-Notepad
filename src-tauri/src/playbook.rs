//! Playbooks: markdown files in `playbooks/` whose `## headings` are steps.
//!
//! ```markdown
//! ---
//! type: playbook
//! id: web
//! services: [http, https]
//! ports: [80, 443]
//! ---
//! # Web service
//!
//! ## What is the site built with?
//! why: Versions point you at documentation and known issues.
//! learn: [owasp-wstg, hacktricks]
//!
//! ```bash
//! your command, with {{IP}} {{DOMAIN}} {{PORT}} ...
//! ```
//! ```
//!
//! Service playbooks match on `services` / `ports`; phase playbooks match on
//! `phases` (and optionally `os`). Step progress is stored in the note it
//! applies to (a service note or box.md) under `steps:`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::boxes::{self, sanitize, Profile};
use crate::error::{AppError, Result};
use crate::frontmatter::{self, Frontmatter, Value};
use crate::references;
use crate::services::{self, ServiceSummary};
use crate::template::{self, Rendered, Var};
use crate::validate;
use crate::vault::{is_deceptive, Vault};

pub const PLAYBOOKS_DIR: &str = "playbooks";
const MAX_CMD_BYTES: usize = 4096;

/// Starter content, written only where a file doesn't exist yet.
const SEEDS: &[(&str, &str)] = &[
    ("playbooks/recon.md", include_str!("../resources/playbooks/recon.md")),
    ("playbooks/enumeration.md", include_str!("../resources/playbooks/enumeration.md")),
    ("playbooks/web.md", include_str!("../resources/playbooks/web.md")),
    ("playbooks/smb.md", include_str!("../resources/playbooks/smb.md")),
    ("playbooks/ftp.md", include_str!("../resources/playbooks/ftp.md")),
    ("playbooks/ssh.md", include_str!("../resources/playbooks/ssh.md")),
    ("playbooks/dns.md", include_str!("../resources/playbooks/dns.md")),
    ("playbooks/snmp.md", include_str!("../resources/playbooks/snmp.md")),
    ("playbooks/active-directory.md", include_str!("../resources/playbooks/active-directory.md")),
    ("playbooks/databases.md", include_str!("../resources/playbooks/databases.md")),
    ("playbooks/remote-access.md", include_str!("../resources/playbooks/remote-access.md")),
    ("playbooks/foothold.md", include_str!("../resources/playbooks/foothold.md")),
    ("playbooks/linux-privesc.md", include_str!("../resources/playbooks/linux-privesc.md")),
    ("playbooks/windows-privesc.md", include_str!("../resources/playbooks/windows-privesc.md")),
    ("playbooks/retrospective.md", include_str!("../resources/playbooks/retrospective.md")),
    ("profiles/parrot.md", include_str!("../resources/profiles/parrot.md")),
    ("profiles/kali.md", include_str!("../resources/profiles/kali.md")),
    ("templates/technique.md", include_str!("../resources/templates/technique.md")),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StepState {
    Todo,
    Done,
    Skipped,
    Found,
}

impl StepState {
    fn as_str(self) -> &'static str {
        match self {
            StepState::Todo => "todo",
            StepState::Done => "done",
            StepState::Skipped => "skipped",
            StepState::Found => "found",
        }
    }
    fn parse(s: &str) -> Option<Self> {
        match s {
            "done" => Some(StepState::Done),
            "skipped" => Some(StepState::Skipped),
            "found" => Some(StepState::Found),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Step {
    pub id: String,
    pub ask: String,
    pub why: String,
    pub learn: Vec<String>,
    pub cmd: String,
    start: usize,
    end: usize,
    fence: Option<(usize, usize)>,
}

#[derive(Debug, Clone)]
pub struct Playbook {
    pub id: String,
    pub title: String,
    pub path: String,
    services: Vec<String>,
    ports: Vec<u16>,
    phases: Vec<String>,
    os: Vec<String>,
    pub steps: Vec<Step>,
}

pub fn slug(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars().flat_map(char::to_lowercase) {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
        if out.len() >= 48 {
            break;
        }
    }
    let out = out.trim_end_matches('-').to_string();
    if out.is_empty() { "step".into() } else { out }
}

fn list_value(fm: &Frontmatter, key: &str) -> Vec<String> {
    let items = match fm.get(key) {
        Some(Value::List(l)) => l.clone(),
        Some(Value::Scalar(s)) if !s.is_empty() => vec![s.clone()],
        _ => Vec::new(),
    };
    items.iter().map(|s| s.trim().to_ascii_lowercase()).filter(|s| !s.is_empty()).collect()
}

fn fence_len(line: &str) -> Option<usize> {
    let n = line.trim_start().chars().take_while(|c| *c == '`').count();
    (n >= 3).then_some(n)
}

fn closes(line: &str, open: usize) -> bool {
    fence_len(line).is_some_and(|m| m >= open) && line.trim().chars().all(|c| c == '`')
}

fn parse_learn(s: &str) -> Vec<String> {
    s.trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .split(',')
        .map(|x| x.trim().trim_matches(['"', '\'']).to_ascii_lowercase())
        .filter(|x| !x.is_empty())
        .take(8)
        .collect()
}

/// Commands that are only blank lines or `#` comments count as "not set yet".
fn has_command(cmd: &str) -> bool {
    cmd.lines().any(|l| !l.trim().is_empty() && !l.trim_start().starts_with('#'))
}

pub fn parse(path: &str, doc: &str) -> Result<Playbook> {
    let (fm, body) = frontmatter::split(doc).map_err(|e| AppError::Rejected(format!("{path}: {e}")))?;
    let fm = fm.unwrap_or_default();
    let stem = path.rsplit('/').next().unwrap_or(path).trim_end_matches(".md");
    let id = match fm.get("id") {
        Some(Value::Scalar(s)) if !s.is_empty() => slug(s),
        _ => slug(stem),
    };
    let mut title = match fm.get("title") {
        Some(Value::Scalar(s)) if !s.is_empty() => Some(s.clone()),
        _ => None,
    };

    let fm_lines = doc[..doc.len() - body.len()].lines().count();
    let lines: Vec<&str> = doc.lines().collect();
    let mut steps: Vec<Step> = Vec::new();
    let mut cur: Option<Step> = None;
    let mut i = fm_lines;
    while i < lines.len() {
        let line = lines[i];
        if let Some(h) = line.strip_prefix("## ") {
            if let Some(mut s) = cur.take() {
                s.end = i;
                steps.push(s);
            }
            cur = Some(Step {
                id: String::new(),
                ask: h.trim().to_string(),
                why: String::new(),
                learn: Vec::new(),
                cmd: String::new(),
                start: i,
                end: lines.len(),
                fence: None,
            });
        } else if let Some(h) = line.strip_prefix("# ") {
            if cur.is_none() && title.is_none() {
                title = Some(h.trim().to_string());
            }
        } else if let Some(n) = fence_len(line) {
            let mut j = i + 1;
            while j < lines.len() && !closes(lines[j], n) {
                j += 1;
            }
            if let Some(s) = cur.as_mut().filter(|s| s.fence.is_none()) {
                s.fence = Some((i, j.min(lines.len() - 1)));
                s.cmd = lines[i + 1..j.min(lines.len())].join("\n");
            }
            i = j + 1;
            continue;
        } else if let Some(s) = cur.as_mut() {
            let t = line.trim();
            if let Some(w) = t.strip_prefix("why:") {
                s.why = w.trim().to_string();
            } else if let Some(l) = t.strip_prefix("learn:") {
                s.learn = parse_learn(l);
            }
        }
        i += 1;
    }
    if let Some(mut s) = cur.take() {
        s.end = lines.len();
        steps.push(s);
    }
    let mut seen: Vec<String> = Vec::new();
    for s in &mut steps {
        let base = slug(&s.ask);
        let mut id = base.clone();
        let mut n = 2;
        while seen.contains(&id) {
            id = format!("{base}-{n}");
            n += 1;
        }
        seen.push(id.clone());
        s.id = id;
    }
    Ok(Playbook {
        title: title.unwrap_or_else(|| stem.to_string()),
        path: path.to_string(),
        services: list_value(&fm, "services"),
        ports: list_value(&fm, "ports").iter().filter_map(|p| p.parse().ok()).collect(),
        phases: list_value(&fm, "phases"),
        os: list_value(&fm, "os"),
        steps,
        id,
    })
}

/// All playbooks in the vault, plus readable errors for any that failed.
pub fn load_all(vault: &Vault) -> (Vec<Playbook>, Vec<String>) {
    let (mut out, mut errors): (Vec<Playbook>, Vec<String>) = (Vec::new(), Vec::new());
    for path in vault.list_md(PLAYBOOKS_DIR) {
        match vault.read_note(&path).and_then(|d| parse(&path, &d)) {
            Ok(pb) if out.iter().any(|o| o.id == pb.id) => {
                errors.push(format!("{path}: duplicate playbook id {:?}", pb.id))
            }
            Ok(pb) => out.push(pb),
            Err(e) => errors.push(e.to_string()),
        }
    }
    (out, errors)
}

/// Vault paths of the starter files.
#[cfg(test)]
pub fn seed_paths() -> impl Iterator<Item = &'static str> {
    SEEDS.iter().map(|(p, _)| *p)
}

/// Write the starter playbooks, profiles and templates that don't exist yet.
pub fn seed(vault: &Vault) -> Result<usize> {
    let mut written = 0;
    for (path, content) in SEEDS {
        let dir = path.split('/').next().unwrap_or_default();
        if !vault.dir_exists(dir) {
            vault.create_folder("", dir)?;
        }
        match vault.create_file(path, content) {
            Ok(()) => written += 1,
            Err(AppError::Exists(_)) => {}
            Err(e) => return Err(e),
        }
    }
    Ok(written)
}

pub(crate) fn profile_vars(vault: &Vault, profile: Profile) -> BTreeMap<String, String> {
    let path = format!("profiles/{}.md", profile.as_str());
    let Ok(doc) = vault.read_note(&path) else { return BTreeMap::new() };
    let Ok((Some(fm), _)) = frontmatter::split(&doc) else { return BTreeMap::new() };
    match fm.get("vars") {
        Some(Value::Map(m)) => m
            .iter()
            .filter_map(|(k, v)| Some((validate::var_name(k).ok()?, validate::var_value(v).ok()?)))
            .collect(),
        _ => BTreeMap::new(),
    }
}

fn read_states(vault: &Vault, note: &str) -> BTreeMap<String, StepState> {
    let Ok(doc) = vault.read_note(note) else { return BTreeMap::new() };
    let Ok((Some(fm), _)) = frontmatter::split(&doc) else { return BTreeMap::new() };
    match fm.get("steps") {
        Some(Value::Map(m)) => m.iter().filter_map(|(k, v)| Some((k.clone(), StepState::parse(v)?))).collect(),
        _ => BTreeMap::new(),
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RefView {
    id: String,
    title: String,
    known: bool,
    available: bool,
    retired_only: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StepView {
    id: String,
    key: String,
    ask: String,
    why: String,
    learn: Vec<RefView>,
    /// The command template as written in the playbook ("" if not set yet).
    template: String,
    /// The command with variables filled in, ready to copy.
    cmd: Option<Rendered>,
    state: StepState,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybookView {
    id: String,
    title: String,
    path: String,
    steps: Vec<StepView>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Guide {
    /// "service" for a service note, "box" otherwise (phase playbooks).
    context: &'static str,
    /// The note where step progress for this context is stored.
    state_note: String,
    service: Option<ServiceSummary>,
    playbooks: Vec<PlaybookView>,
    installed: bool,
    errors: Vec<String>,
}

pub fn guide(vault: &Vault, box_name: &str, note: &str) -> Result<Guide> {
    let bx = boxes::get(vault, box_name)?;
    let m = &bx.meta;
    let service = note
        .starts_with(&format!("{}/", boxes::services_dir(&m.name)))
        .then(|| services::read(vault, note))
        .flatten();
    let (context, state_note) = match &service {
        Some(_) => ("service", note.to_string()),
        None => ("box", bx.notes.clone()),
    };
    let states = read_states(vault, &state_note);
    let (all, errors) = load_all(vault);

    // Variables: profile < box vars < built-ins (validated, so trusted).
    let mut vars: BTreeMap<String, Var> = BTreeMap::new();
    let untrusted = |v: &String| Var { value: v.clone(), trusted: false };
    for (k, v) in profile_vars(vault, m.profile).iter().chain(m.vars.iter()) {
        vars.insert(k.clone(), untrusted(v));
    }
    let trusted = |v: String| Var { value: v, trusted: true };
    vars.insert("IP".into(), trusted(m.ip.clone().unwrap_or_default()));
    vars.insert("DOMAIN".into(), trusted(m.domain.clone().unwrap_or_default()));
    vars.insert("HOSTS".into(), trusted(boxes::host_names(m).join(" ")));
    vars.insert("BOX".into(), Var { value: m.name.clone(), trusted: false });
    if let Some(s) = &service {
        vars.insert("PORT".into(), trusted(s.port.to_string()));
        vars.insert("PROTO".into(), trusted(s.proto.clone()));
        vars.insert("SERVICE".into(), trusted(s.service.clone()));
    }

    let matches = |pb: &Playbook| match &service {
        Some(s) => pb.services.contains(&s.service) || pb.ports.contains(&s.port),
        None => {
            pb.phases.iter().any(|p| p == m.phase.as_str()) && (pb.os.is_empty() || pb.os.iter().any(|o| o == m.os.as_str()))
        }
    };
    let playbooks = all
        .iter()
        .filter(|pb| matches(pb))
        .map(|pb| PlaybookView {
            id: pb.id.clone(),
            title: pb.title.clone(),
            path: pb.path.clone(),
            steps: pb
                .steps
                .iter()
                .map(|s| {
                    let key = format!("{}_{}", pb.id, s.id);
                    StepView {
                        state: states.get(&key).copied().unwrap_or(StepState::Todo),
                        key,
                        id: s.id.clone(),
                        ask: s.ask.clone(),
                        why: s.why.clone(),
                        learn: s
                            .learn
                            .iter()
                            .map(|id| match references::find(id) {
                                Some(r) => RefView {
                                    id: id.clone(),
                                    title: r.title.into(),
                                    known: true,
                                    available: !r.retired_only || m.retired,
                                    retired_only: r.retired_only,
                                },
                                None => RefView { id: id.clone(), title: id.clone(), known: false, available: false, retired_only: false },
                            })
                            .collect(),
                        template: if has_command(&s.cmd) { s.cmd.clone() } else { String::new() },
                        cmd: has_command(&s.cmd).then(|| template::render(&s.cmd, &vars)),
                    }
                })
                .collect(),
        })
        .collect();

    Ok(Guide {
        context,
        state_note,
        service,
        playbooks,
        installed: !vault.list_md(PLAYBOOKS_DIR).is_empty(),
        errors,
    })
}

/// Only box.md and service notes inside a box can hold step progress.
fn check_state_note(note: &str) -> Result<()> {
    let parts: Vec<&str> = note.split('/').collect();
    let ok = match parts.as_slice() {
        [boxes::BOXES_DIR, name, "box.md"] => validate::box_name(name).is_ok(),
        [boxes::BOXES_DIR, name, "services", file] => validate::box_name(name).is_ok() && file.ends_with(".md"),
        _ => false,
    };
    if ok { Ok(()) } else { Err(AppError::Rejected(format!("{note}: not a box or service note"))) }
}

pub fn set_step_state(vault: &Vault, note: &str, key: &str, state: StepState) -> Result<()> {
    check_state_note(note)?;
    let key_ok = (3..=100).contains(&key.len())
        && key.contains('_')
        && key.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_');
    if !key_ok {
        return Err(AppError::Rejected(format!("invalid step key {key:?}")));
    }
    let doc = vault.read_note(note)?;
    let (fm, body) = frontmatter::split(&doc).map_err(AppError::Rejected)?;
    let mut fm = fm.ok_or_else(|| AppError::Rejected(format!("{note} has no frontmatter")))?;
    let mut map = match fm.get("steps") {
        Some(Value::Map(m)) => m.clone(),
        _ => Vec::new(),
    };
    map.retain(|(k, _)| k != key);
    if state != StepState::Todo {
        map.push((key.to_string(), state.as_str().to_string()));
    }
    fm.set("steps", Value::Map(map));
    vault.write_note(note, &format!("{}{}", frontmatter::serialize(&fm), body))
}

/// Save (or clear, with an empty string) the command under a playbook step.
/// Only that step's code block changes; the rest of the file is untouched.
pub fn set_step_command(vault: &Vault, playbook_id: &str, step_id: &str, cmd: &str) -> Result<()> {
    if cmd.len() > MAX_CMD_BYTES {
        return Err(AppError::Rejected(format!("command is longer than {MAX_CMD_BYTES} bytes")));
    }
    let cmd = sanitize(cmd);
    if cmd.chars().any(is_deceptive) {
        return Err(AppError::Rejected("command contains invisible or bidi characters".into()));
    }
    let cmd = cmd.trim_matches('\n').trim_end();
    let (all, _) = load_all(vault);
    let pb = all.iter().find(|p| p.id == playbook_id).ok_or_else(|| AppError::NotFound(format!("playbook {playbook_id}")))?;
    let step = pb.steps.iter().find(|s| s.id == step_id).ok_or_else(|| AppError::NotFound(format!("step {step_id}")))?;

    let doc = vault.read_note(&pb.path)?;
    let mut lines: Vec<String> = doc.lines().map(str::to_string).collect();
    let block: Vec<String> = if cmd.trim().is_empty() {
        Vec::new()
    } else {
        let longest = cmd.split(|c| c != '`').map(str::len).max().unwrap_or(0);
        let fence = "`".repeat(longest.max(2) + 1);
        std::iter::once(format!("{fence}bash")).chain(cmd.lines().map(str::to_string)).chain(std::iter::once(fence)).collect()
    };
    match step.fence {
        Some((a, b)) => {
            lines.splice(a..=b, block);
        }
        None if !block.is_empty() => {
            let last = (step.start..step.end).rev().find(|&i| !lines[i].trim().is_empty()).unwrap_or(step.start);
            let mut insert = vec![String::new()];
            insert.extend(block);
            lines.splice(last + 1..last + 1, insert);
        }
        None => {}
    }
    let mut out = lines.join("\n");
    out.push('\n');
    vault.write_note(&pb.path, &out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boxes::{Difficulty, NewBox, Os, Phase};

    const PB: &str = "---\ntype: playbook\nid: web\nservices: [http, https]\nports: [8080]\n---\n# Web service\n\nIntro text.\n\n## What is it built with?\nwhy: Versions matter.\nlearn: [owasp-wstg, nope, 0xdf]\n\n## What is it built with?\n\n```bash\n# placeholder only\n```\n\n## Hidden content?\n\n````bash\ncurl -s http://{{DOMAIN}}:{{PORT}}/ -H 'X: ```'\n````\n\nTrailing notes.\n";

    fn setup() -> (tempfile::TempDir, Vault) {
        let dir = tempfile::tempdir().unwrap();
        let v = Vault::open(dir.path()).unwrap();
        v.create_folder("", "playbooks").unwrap();
        v.create_file("playbooks/web.md", PB).unwrap();
        boxes::create(
            &v,
            NewBox {
                name: "Lame".into(),
                ip: "10.10.10.3".into(),
                domain: "lame.htb".into(),
                hosts: vec![],
                os: Os::Linux,
                difficulty: Difficulty::Easy,
                profile: Profile::Parrot,
                vars: BTreeMap::new(),
            },
        )
        .unwrap();
        crate::services::import(&v, "Lame", "Nmap scan report for 10.10.10.3\n80/tcp open http Apache\n", "test").unwrap();
        (dir, v)
    }

    #[test]
    fn parses_steps() {
        let pb = parse("playbooks/web.md", PB).unwrap();
        assert_eq!(pb.title, "Web service");
        let ids: Vec<_> = pb.steps.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(ids, ["what-is-it-built-with", "what-is-it-built-with-2", "hidden-content"]);
        assert_eq!(pb.steps[0].learn, ["owasp-wstg", "nope", "0xdf"]);
        assert!(!has_command(&pb.steps[1].cmd));
        assert!(pb.steps[2].cmd.contains("H 'X: ```'"));
    }

    #[test]
    fn guide_renders_and_gates_references() {
        let (_d, v) = setup();
        let g = guide(&v, "Lame", "boxes/Lame/services/80-http.md").unwrap();
        assert_eq!(g.context, "service");
        assert_eq!(g.playbooks.len(), 1);
        let steps = &g.playbooks[0].steps;
        let cmd = steps[2].cmd.as_ref().unwrap();
        assert_eq!(cmd.text, "curl -s http://lame.htb:80/ -H 'X: ```'");
        assert!(cmd.missing.is_empty());
        let learn = &steps[0].learn;
        assert!(learn[0].known && learn[0].available);
        assert!(!learn[1].known);
        assert!(learn[2].retired_only && !learn[2].available, "writeups hidden on active boxes");

        // Box context shows phase playbooks only (none here).
        let g = guide(&v, "Lame", "boxes/Lame/box.md").unwrap();
        assert_eq!(g.context, "box");
        assert!(g.playbooks.is_empty());
    }

    #[test]
    fn step_state_roundtrip() {
        let (_d, v) = setup();
        let note = "boxes/Lame/services/80-http.md";
        set_step_state(&v, note, "web_hidden-content", StepState::Found).unwrap();
        let g = guide(&v, "Lame", note).unwrap();
        assert_eq!(g.playbooks[0].steps[2].state, StepState::Found);
        set_step_state(&v, note, "web_hidden-content", StepState::Todo).unwrap();
        assert!(!v.read_note(note).unwrap().contains("web_hidden-content"));
        assert!(set_step_state(&v, "Welcome.md", "web_x", StepState::Done).is_err());
        assert!(set_step_state(&v, note, "../x", StepState::Done).is_err());
    }

    #[test]
    fn set_command_edits_only_that_step() {
        let (_d, v) = setup();
        set_step_command(&v, "web", "what-is-it-built-with", "whatweb http://{{DOMAIN}}").unwrap();
        set_step_command(&v, "web", "what-is-it-built-with-2", "echo `id`").unwrap();
        let doc = v.read_note("playbooks/web.md").unwrap();
        assert!(doc.contains("learn: [owasp-wstg, nope, 0xdf]\n\n```bash\nwhatweb http://{{DOMAIN}}\n```\n\n## What"), "{doc}");
        assert!(doc.contains("```bash\necho `id`\n```"), "{doc}");
        assert!(!doc.contains("placeholder only"));
        assert!(doc.ends_with("Trailing notes.\n"));
        // Clearing removes the block.
        set_step_command(&v, "web", "what-is-it-built-with", "").unwrap();
        assert!(!v.read_note("playbooks/web.md").unwrap().contains("whatweb"));
        assert!(set_step_command(&v, "web", "hidden-content", "a\u{202E}b").is_err());
    }

    #[test]
    fn seeds_parse_cleanly_and_match() {
        let dir = tempfile::tempdir().unwrap();
        let v = Vault::open(dir.path()).unwrap();
        assert_eq!(seed(&v).unwrap(), SEEDS.len());
        assert_eq!(seed(&v).unwrap(), 0, "never overwrites");
        let (all, errors) = load_all(&v);
        assert!(errors.is_empty(), "{errors:?}");
        for pb in &all {
            assert!(!pb.steps.is_empty(), "{} has no steps", pb.id);
            for s in &pb.steps {
                for id in &s.learn {
                    assert!(references::find(id).is_some(), "{}: unknown reference {id}", pb.id);
                }
            }
        }
        for phase in [Phase::Recon, Phase::Enum, Phase::Foothold, Phase::Privesc, Phase::Retro] {
            assert!(all.iter().any(|p| p.phases.iter().any(|x| x == phase.as_str())), "no playbook for {phase:?}");
        }
        assert!(!profile_vars(&v, Profile::Parrot).is_empty());
    }
}
