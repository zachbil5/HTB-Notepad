//! Promoting a retrospective lesson into a playbook (docs/features.md#lessons-into-playbooks): a line
//! under "Playbook changes" in a box's retro.md becomes a new step at the
//! end of a playbook, or a hint on one of its steps. Only inserts lines, so
//! the rest of the playbook keeps its bytes. Whether a lesson was already
//! added is worked out from the playbooks, so retro.md is never edited.
//! Not here: reading the lessons out of retro.md (boxes/retro.rs).

use serde::Serialize;

use crate::boxes;
use crate::error::{AppError, Result};
use crate::vault::Vault;

use super::parse::{load_all, Playbook, MAX_HINTS};
use crate::lines::insert_lines;

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Lesson {
    pub text: String,
    /// The playbook it's already in (as a step or a hint), if any.
    pub added_to: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TargetStep {
    pub id: String,
    pub ask: String,
    /// Room for one more hint (a ladder has at most MAX_HINTS).
    pub can_hint: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Target {
    pub id: String,
    pub title: String,
    pub steps: Vec<TargetStep>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Lessons {
    /// The box's retro.md, if it exists yet.
    pub retro: Option<String>,
    pub lessons: Vec<Lesson>,
    /// Where a lesson can go.
    pub playbooks: Vec<Target>,
}

/// Steps and hints are compared ignoring case and surrounding space.
fn same(a: &str, b: &str) -> bool {
    a.trim().eq_ignore_ascii_case(b.trim())
}

fn already_in<'a>(all: &'a [Playbook], text: &str) -> Option<&'a Playbook> {
    all.iter().find(|pb| pb.steps.iter().any(|s| same(&s.ask, text) || s.hints.iter().any(|h| same(h, text))))
}

fn box_lessons(vault: &Vault, box_name: &str) -> Result<(Option<String>, Vec<String>)> {
    let bx = boxes::get(vault, box_name)?;
    let Some(retro) = bx.retro else { return Ok((None, Vec::new())) };
    let doc = vault.read_note(&retro)?;
    Ok((Some(retro), boxes::playbook_changes(&doc)))
}

pub fn lessons(vault: &Vault, box_name: &str) -> Result<Lessons> {
    let (retro, texts) = box_lessons(vault, box_name)?;
    let (all, _) = load_all(vault);
    Ok(Lessons {
        retro,
        lessons: texts.into_iter().map(|t| Lesson { added_to: already_in(&all, &t).map(|p| p.title.clone()), text: t }).collect(),
        playbooks: all
            .iter()
            .map(|pb| Target {
                id: pb.id.clone(),
                title: pb.title.clone(),
                steps: pb
                    .steps
                    .iter()
                    .map(|s| TargetStep { id: s.id.clone(), ask: s.ask.clone(), can_hint: s.hints.len() < MAX_HINTS })
                    .collect(),
            })
            .collect(),
    })
}

/// Add one of the box's lessons to a playbook: as a hint on `step_id`, or
/// as a new last step. Returns the playbook's title. Only text that is a
/// lesson in the box's retro.md is accepted, and never twice.
pub fn promote(vault: &Vault, box_name: &str, text: &str, playbook_id: &str, step_id: Option<&str>) -> Result<String> {
    let (_, texts) = box_lessons(vault, box_name)?;
    let text = texts
        .into_iter()
        .find(|t| t == text.trim())
        .ok_or_else(|| AppError::Rejected("that line isn't under Playbook changes in this box's retrospective".into()))?;
    let (all, _) = load_all(vault);
    if let Some(pb) = already_in(&all, &text) {
        return Err(AppError::Exists(format!("already in {}", pb.title)));
    }
    let pb = all.iter().find(|p| p.id == playbook_id).ok_or_else(|| AppError::NotFound(format!("playbook {playbook_id}")))?;
    let doc = vault.read_note(&pb.path)?;
    let insert = match step_id {
        Some(id) => {
            let step = pb.steps.iter().find(|s| s.id == id).ok_or_else(|| AppError::NotFound(format!("step {id}")))?;
            if step.hints.len() >= MAX_HINTS {
                return Err(AppError::Rejected(format!("that step already has {MAX_HINTS} hints")));
            }
            // After its other hints: the newest rung is the last one.
            (step.meta_end, vec![format!("hint: {text}")])
        }
        None => {
            let why = format!("why: From the {} retrospective.", boxes::get(vault, box_name)?.meta.name);
            (usize::MAX, vec![String::new(), format!("## {text}"), why])
        }
    };
    vault.write_note(&pb.path, &insert_lines(&doc, vec![insert]))?;
    Ok(pb.title.clone())
}
