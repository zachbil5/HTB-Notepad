//! The guide shown in the side panel: the playbooks that match the open note,
//! with commands rendered for this box and references gated by HTB rules.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::boxes::{self, Profile};
use crate::error::Result;
use crate::frontmatter::{self, Value};
use crate::references;
use crate::services::{self, ServiceSummary};
use crate::template::{self, Rendered, Var};
use crate::validate;
use crate::vault::Vault;

use super::parse::{has_command, load_all, Playbook, PLAYBOOKS_DIR};
use super::coverage::{coverage, Coverage};
use super::parse::Step;
use super::progress::{read_progress, Progress, StepState};

pub fn profile_vars(vault: &Vault, profile: Profile) -> BTreeMap<String, String> {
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

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RefView {
    pub(super) id: String,
    pub(super) title: String,
    pub(super) known: bool,
    pub(super) available: bool,
    pub(super) retired_only: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StepView {
    pub(super) id: String,
    pub(super) key: String,
    pub(super) ask: String,
    pub(super) why: String,
    pub(super) learn: Vec<RefView>,
    /// The command template as written in the playbook ("" if not set yet).
    pub(super) template: String,
    /// The command with variables filled in, ready to copy.
    pub(super) cmd: Option<Rendered>,
    pub(super) state: StepState,
    /// The hints you may see: those revealed so far, or all of them once the
    /// step is finished. Unrevealed hints never leave Rust.
    pub(super) hints: Vec<String>,
    /// Rungs on this step's ladder: its hints, plus your command if it has
    /// one. 0 for a step without hints, which works as it always did.
    pub(super) hint_rungs: usize,
    /// Rungs revealed while the step was open (what the metric counts).
    pub(super) hints_revealed: usize,
    /// Your command exists but is the last rung and isn't revealed yet;
    /// `template` and `cmd` are empty until it is.
    pub(super) cmd_hidden: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybookView {
    pub(super) id: String,
    pub(super) title: String,
    pub(super) path: String,
    pub(super) steps: Vec<StepView>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Guide {
    /// "service" for a service note, "box" otherwise (phase playbooks).
    pub(super) context: &'static str,
    /// The note where step progress for this context is stored.
    pub(super) state_note: String,
    pub(super) service: Option<ServiceSummary>,
    pub(super) playbooks: Vec<PlaybookView>,
    pub(super) installed: bool,
    pub(super) errors: Vec<String>,
    /// What this box hasn't tried yet, box-wide (docs/features.md#coverage-panel).
    pub(super) coverage: Coverage,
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
    let Progress { states, hints } = read_progress(vault, &state_note);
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
        Some(s) => pb.applies_to_service(s),
        None => pb.applies_to_phase(m.phase, m.os),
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
                    let state = states.get(&key).copied().unwrap_or(StepState::Todo);
                    let shown = hints.get(&key).copied().unwrap_or(0);
                    step_view(s, key, state, shown, &vars, m.retired)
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
        coverage: coverage(vault, &bx, &all),
        errors,
    })
}

/// One step as the panel shows it. The hint ladder (docs/features.md#hint-ladder) is decided
/// here, so the UI can't show a rung early: while a step with hints is still
/// todo, only revealed hints are sent, and your command is held back until it
/// is the next rung and revealed. A finished step shows everything.
fn step_view(s: &Step, key: String, state: StepState, shown: usize, vars: &BTreeMap<String, Var>, retired: bool) -> StepView {
    let has_cmd = has_command(&s.cmd);
    let hint_rungs = s.hint_rungs();
    let hints_revealed = shown.min(hint_rungs);
    let open = hint_rungs == 0 || state != StepState::Todo || hints_revealed >= hint_rungs;
    let visible = if open { s.hints.len() } else { hints_revealed.min(s.hints.len()) };
    let cmd_hidden = has_cmd && !open;
    StepView {
        state,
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
                    available: !r.retired_only || retired,
                    retired_only: r.retired_only,
                },
                None => RefView { id: id.clone(), title: id.clone(), known: false, available: false, retired_only: false },
            })
            .collect(),
        template: if has_cmd && !cmd_hidden { s.cmd.clone() } else { String::new() },
        cmd: (has_cmd && !cmd_hidden).then(|| template::render(&s.cmd, vars)),
        hints: s.hints[..visible].to_vec(),
        hint_rungs,
        hints_revealed,
        cmd_hidden,
    }
}
