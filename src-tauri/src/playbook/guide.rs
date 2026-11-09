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
use super::progress::{read_states, StepState};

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
