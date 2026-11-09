//! Step progress (todo, done, skipped, found), stored in the frontmatter of
//! the note it applies to: box.md or a service note.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::boxes::BOXES_DIR;
use crate::error::{AppError, Result};
use crate::frontmatter::{self, Value};
use crate::validate;
use crate::vault::Vault;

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

pub(super) fn read_states(vault: &Vault, note: &str) -> BTreeMap<String, StepState> {
    let Ok(doc) = vault.read_note(note) else { return BTreeMap::new() };
    let Ok((Some(fm), _)) = frontmatter::split(&doc) else { return BTreeMap::new() };
    match fm.get("steps") {
        Some(Value::Map(m)) => m.iter().filter_map(|(k, v)| Some((k.clone(), StepState::parse(v)?))).collect(),
        _ => BTreeMap::new(),
    }
}

/// Only box.md and service notes inside a box can hold step progress.
fn check_state_note(note: &str) -> Result<()> {
    let parts: Vec<&str> = note.split('/').collect();
    let ok = match parts.as_slice() {
        [BOXES_DIR, name, "box.md"] => validate::box_name(name).is_ok(),
        [BOXES_DIR, name, "services", file] => validate::box_name(name).is_ok() && file.ends_with(".md"),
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
