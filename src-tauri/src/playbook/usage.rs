//! Which playbooks a box has worked through: steps marked done, found or
//! skipped in box.md and its service notes. Not here: storing step states
//! (progress.rs) or matching playbooks to a note (guide.rs).

use serde::Serialize;

use crate::vault::Vault;

use super::parse::load_all;
use super::progress::{read_states, StepState};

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
}

/// Playbooks with at least one marked step in any of `notes`, in playbook order.
pub fn usage(vault: &Vault, notes: &[String]) -> Vec<PlaybookUsage> {
    let states: Vec<_> = notes.iter().map(|n| read_states(vault, n)).collect();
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
            };
            for step in &pb.steps {
                let key = format!("{}_{}", pb.id, step.id);
                for s in states.iter().filter_map(|m| m.get(&key)) {
                    match s {
                        StepState::Done => u.done += 1,
                        StepState::Found => {
                            u.found += 1;
                            u.found_asks.push(step.ask.clone());
                        }
                        StepState::Skipped => u.skipped += 1,
                        StepState::Todo => {}
                    }
                }
            }
            (u.done + u.found + u.skipped > 0).then_some(u)
        })
        .collect()
}
