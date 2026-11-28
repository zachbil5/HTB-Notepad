//! Step progress, stored in the frontmatter of the note it applies to (box.md
//! or a service note): each step's state (todo, done, skipped, found) under
//! `steps:`, and how many hint rungs were revealed under `hints:` (DESIGN §5.6).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::boxes::BOXES_DIR;
use crate::error::{AppError, Result};
use crate::frontmatter::{self, Value};
use crate::validate;
use crate::vault::Vault;

use super::parse::MAX_HINTS;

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

/// One note's step progress.
#[derive(Debug, Default)]
pub(crate) struct Progress {
    pub states: BTreeMap<String, StepState>,
    /// Hint rungs revealed per step key (1 = first hint). Steps never helped
    /// are absent.
    pub hints: BTreeMap<String, usize>,
}

/// The highest rung: every playbook hint plus the worked command.
pub(crate) const MAX_RUNG: usize = MAX_HINTS + 1;

pub(crate) fn read_progress(vault: &Vault, note: &str) -> Progress {
    let Ok(doc) = vault.read_note(note) else { return Progress::default() };
    let Ok((Some(fm), _)) = frontmatter::split(&doc) else { return Progress::default() };
    let map = |key: &str| match fm.get(key) {
        Some(Value::Map(m)) => m.clone(),
        _ => Vec::new(),
    };
    Progress {
        states: map("steps").iter().filter_map(|(k, v)| Some((k.clone(), StepState::parse(v)?))).collect(),
        // Hand edits are clamped, and anything that isn't a rung is ignored.
        hints: map("hints")
            .iter()
            .filter_map(|(k, v)| Some((k.clone(), v.trim().parse::<usize>().ok().filter(|&n| n > 0)?.min(MAX_RUNG))))
            .collect(),
    }
}

pub(super) fn read_states(vault: &Vault, note: &str) -> BTreeMap<String, StepState> {
    read_progress(vault, note).states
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

/// Step keys are `<playbook id>_<step id>`, both slugs.
fn check_key(key: &str) -> Result<()> {
    let ok = (3..=100).contains(&key.len())
        && key.contains('_')
        && key.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_');
    if ok { Ok(()) } else { Err(AppError::Rejected(format!("invalid step key {key:?}"))) }
}

/// Replace (or with `None`, remove) one entry of a frontmatter map, keeping
/// the rest of the note as it is.
fn set_map_entry(vault: &Vault, note: &str, map_key: &str, key: &str, value: Option<String>) -> Result<()> {
    let doc = vault.read_note(note)?;
    let (fm, body) = frontmatter::split(&doc).map_err(AppError::Rejected)?;
    let mut fm = fm.ok_or_else(|| AppError::Rejected(format!("{note} has no frontmatter")))?;
    let mut map = match fm.get(map_key) {
        Some(Value::Map(m)) => m.clone(),
        _ => Vec::new(),
    };
    map.retain(|(k, _)| k != key);
    if let Some(v) = value {
        map.push((key.to_string(), v));
    }
    fm.set(map_key, Value::Map(map));
    vault.write_note(note, &format!("{}{}", frontmatter::serialize(&fm), body))
}

pub fn set_step_state(vault: &Vault, note: &str, key: &str, state: StepState) -> Result<()> {
    check_state_note(note)?;
    check_key(key)?;
    let value = (state != StepState::Todo).then(|| state.as_str().to_string());
    set_map_entry(vault, note, "steps", key, value)
}

/// Record that hint `rung` of a step was revealed. Rungs only go up, one at a
/// time, so the count is an honest record of how much help a step needed
/// (the independence metric reads it).
pub fn reveal_hint(vault: &Vault, note: &str, key: &str, rung: usize) -> Result<()> {
    check_state_note(note)?;
    check_key(key)?;
    let shown = read_progress(vault, note).hints.get(key).copied().unwrap_or(0);
    if rung <= shown {
        return Ok(());
    }
    if rung != shown + 1 || rung > MAX_RUNG {
        return Err(AppError::Rejected(format!("hint {rung} comes after hint {}", shown + 1)));
    }
    set_map_entry(vault, note, "hints", key, Some(rung.to_string()))
}
