//! Which playbooks a box has worked through: steps marked done, found or
//! skipped in box.md and its service notes, and how much hint help those
//! steps needed (docs/features.md#independence-metric). Not here: storing progress (progress.rs) or
//! matching playbooks to a note (guide.rs).

use serde::Serialize;

use crate::vault::Vault;

use super::parse::load_all;
use super::progress::{read_progress, StepState};

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybookUsage {
    pub id: String,
    pub title: String,
    pub path: String,
    /// Steps in the playbook.
    pub steps: usize,
    /// Marked steps, summed over the notes (a service playbook can apply to
    /// several services).
    pub done: usize,
    pub found: usize,
    pub skipped: usize,
    /// The question of each step marked found, once per note it was found in.
    pub found_asks: Vec<String>,
    /// Finished (done or found) steps with a hint ladder, solved without
    /// revealing a rung.
    pub cold: usize,
    /// Finished steps with a hint ladder that needed at least one rung.
    pub hinted: usize,
    /// Rungs revealed on this playbook's steps, finished or not (a rung
    /// you looked at is help taken, even if you then skipped the step).
    pub hints: usize,
}

/// Playbooks with at least one marked step or revealed hint in any of
/// `notes`, in playbook order.
pub fn usage(vault: &Vault, notes: &[String]) -> Vec<PlaybookUsage> {
    let progress: Vec<_> = notes.iter().map(|n| read_progress(vault, n)).collect();
    let (all, _) = load_all(vault);
    all.iter()
        .filter_map(|pb| {
            let mut u = PlaybookUsage {
                id: pb.id.clone(),
                title: pb.title.clone(),
                path: pb.path.clone(),
                steps: pb.steps.len(),
                done: 0,
                found: 0,
                skipped: 0,
                found_asks: Vec::new(),
                cold: 0,
                hinted: 0,
                hints: 0,
            };
            for step in &pb.steps {
                let key = format!("{}_{}", pb.id, step.id);
                let rungs = step.hint_rungs();
                for p in &progress {
                    // Clamped like the guide does, so a playbook that lost
                    // hints since never counts rungs it no longer has.
                    let shown = p.hints.get(&key).copied().unwrap_or(0).min(rungs);
                    u.hints += shown;
                    let state = p.states.get(&key).copied().unwrap_or(StepState::Todo);
                    match state {
                        StepState::Done => u.done += 1,
                        StepState::Found => {
                            u.found += 1;
                            u.found_asks.push(step.ask.clone());
                        }
                        StepState::Skipped => u.skipped += 1,
                        StepState::Todo => {}
                    }
                    if rungs > 0 && matches!(state, StepState::Done | StepState::Found) {
                        if shown == 0 {
                            u.cold += 1
                        } else {
                            u.hinted += 1
                        }
                    }
                }
            }
            (u.done + u.found + u.skipped + u.hints > 0).then_some(u)
        })
        .collect()
}

/// A step marked found in one of `notes`, with its key (`<playbook>_<step>`).
#[derive(Debug, PartialEq)]
pub struct FoundStep {
    pub key: String,
    pub playbook: String,
    pub ask: String,
}

/// Every step marked found in any of `notes`, in playbook order (once per
/// key, however many notes marked it).
pub fn found_steps(vault: &Vault, notes: &[String]) -> Vec<FoundStep> {
    let progress: Vec<_> = notes.iter().map(|n| read_progress(vault, n)).collect();
    let (all, _) = load_all(vault);
    let mut out = Vec::new();
    for pb in &all {
        for step in &pb.steps {
            let key = format!("{}_{}", pb.id, step.id);
            if progress.iter().any(|p| p.states.get(&key) == Some(&StepState::Found)) {
                out.push(FoundStep { key, playbook: pb.title.clone(), ask: step.ask.clone() });
            }
        }
    }
    out
}
