//! Reading playbook files: `## headings` become steps with their `why:`,
//! `learn:`, `hint:` lines and command block.

use crate::boxes::{Os, Phase};
use crate::error::{AppError, Result};
use crate::frontmatter::{self, Frontmatter};
use crate::markdown::{self, Fence};
use crate::services::ServiceSummary;
use crate::vault::Vault;

pub const PLAYBOOKS_DIR: &str = "playbooks";
/// Hint rungs a playbook can give before the worked command (docs/features.md#hint-ladder):
/// a reorienting question, a direction, then the concept and tool name.
pub const MAX_HINTS: usize = 3;
const MAX_HINT_CHARS: usize = 300;

#[derive(Debug, Clone)]
pub struct Step {
    pub id: String,
    pub ask: String,
    pub why: String,
    pub learn: Vec<String>,
    /// `hint:` lines in order, at most `MAX_HINTS`.
    pub hints: Vec<String>,
    pub cmd: String,
    pub(super) start: usize,
    /// The line after the heading and its `why:` / `learn:` / `hint:` lines,
    /// where new hint lines go.
    pub(super) meta_end: usize,
    pub(super) end: usize,
    pub(super) fence: Option<(usize, usize)>,
}

impl Step {
    /// Rungs on this step's hint ladder: its hints, plus your saved command
    /// as the last rung. 0 when it has no hints, so no ladder (docs/features.md#hint-ladder).
    pub(crate) fn hint_rungs(&self) -> usize {
        if self.hints.is_empty() {
            0
        } else {
            self.hints.len() + usize::from(has_command(&self.cmd))
        }
    }
}

#[derive(Debug, Clone)]
pub struct Playbook {
    pub id: String,
    pub title: String,
    pub path: String,
    pub(super) services: Vec<String>,
    pub(super) ports: Vec<u16>,
    pub(super) phases: Vec<String>,
    pub(super) os: Vec<String>,
    pub steps: Vec<Step>,
}

impl Playbook {
    /// A service playbook applies to a service by name or port. The one rule
    /// for both the guide and coverage (docs/features.md#coverage-panel).
    pub(super) fn applies_to_service(&self, s: &ServiceSummary) -> bool {
        self.services.contains(&s.service) || self.ports.contains(&s.port)
    }

    /// A phase playbook applies to its phases, on any OS unless it names some.
    pub(super) fn applies_to_phase(&self, phase: Phase, os: Os) -> bool {
        self.phases.iter().any(|p| p == phase.as_str()) && (self.os.is_empty() || self.os.iter().any(|o| o == os.as_str()))
    }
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
    if out.is_empty() {
        "step".into()
    } else {
        out
    }
}

fn list_value(fm: &Frontmatter, key: &str) -> Vec<String> {
    fm.list(key).iter().map(|s| s.trim().to_ascii_lowercase()).collect()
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
pub(super) fn has_command(cmd: &str) -> bool {
    cmd.lines().any(|l| !l.trim().is_empty() && !l.trim_start().starts_with('#'))
}

pub fn parse(path: &str, doc: &str) -> Result<Playbook> {
    let (fm, body) = frontmatter::split(doc).map_err(|e| AppError::Rejected(format!("{path}: {e}")))?;
    let fm = fm.unwrap_or_default();
    let stem = path.rsplit('/').next().unwrap_or(path).trim_end_matches(".md");
    let id = slug(Some(fm.text("id")).filter(|s| !s.is_empty()).unwrap_or(stem));
    let mut title = Some(fm.text("title")).filter(|s| !s.is_empty()).map(str::to_string);

    let fm_lines = doc[..doc.len() - body.len()].lines().count();
    let lines: Vec<&str> = doc.lines().collect();
    let mut steps: Vec<Step> = Vec::new();
    let mut cur: Option<Step> = None;
    let mut i = fm_lines;
    while i < lines.len() {
        let line = lines[i];
        let heading = markdown::heading(line);
        if let Some((2, h)) = heading {
            if let Some(mut s) = cur.take() {
                s.end = i;
                steps.push(s);
            }
            cur = Some(Step {
                id: String::new(),
                ask: h.trim().to_string(),
                why: String::new(),
                learn: Vec::new(),
                hints: Vec::new(),
                cmd: String::new(),
                start: i,
                meta_end: i + 1,
                end: lines.len(),
                fence: None,
            });
        } else if let Some((1, h)) = heading {
            if cur.is_none() && title.is_none() {
                title = Some(h.trim().to_string());
            }
        } else if let Some(fence) = Fence::open(line) {
            let mut j = i + 1;
            while j < lines.len() && !fence.is_closed_by(lines[j]) {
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
            let meta = if let Some(w) = t.strip_prefix("why:") {
                s.why = w.trim().to_string();
                true
            } else if let Some(l) = t.strip_prefix("learn:") {
                s.learn = parse_learn(l);
                true
            } else if let Some(h) = t.strip_prefix("hint:") {
                let h: String = h.trim().chars().take(MAX_HINT_CHARS).collect();
                if !h.is_empty() && s.hints.len() < MAX_HINTS {
                    s.hints.push(h);
                }
                true
            } else {
                false
            };
            if meta && s.fence.is_none() {
                s.meta_end = i + 1;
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
            Ok(pb) if out.iter().any(|o| o.id == pb.id) => errors.push(format!("{path}: duplicate playbook id {:?}", pb.id)),
            Ok(pb) => out.push(pb),
            Err(e) => errors.push(e.to_string()),
        }
    }
    (out, errors)
}
