//! "What haven't I tried?" (docs/features.md#coverage-panel): for one box, every service with
//! the playbook steps still untouched on it (or no playbook at all), and
//! every phase up to the current one with its untouched steps, flagging
//! phases you moved past without trying anything. A pure read of step
//! progress already stored. Not here: which playbooks apply (the rules are
//! on `Playbook`), storing progress (progress.rs).

use serde::Serialize;

use crate::boxes::{BoxView, Phase};
use crate::vault::Vault;

use super::parse::Playbook;
use super::progress::{read_progress, StepState};

/// A step nobody has marked yet.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Untried {
    pub playbook: String,
    pub ask: String,
}

/// Steps in the playbooks that apply, and which are still todo.
#[derive(Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Tally {
    pub playbooks: usize,
    pub steps: usize,
    pub untried: Vec<Untried>,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceCoverage {
    pub path: String,
    pub port: u16,
    pub proto: String,
    pub service: String,
    /// `playbooks` is 0 when no playbook matches this service.
    pub tally: Tally,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PhaseCoverage {
    pub phase: Phase,
    pub current: bool,
    /// An earlier phase with playbooks in which no step was marked.
    pub skipped: bool,
    pub tally: Tally,
}

#[derive(Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Coverage {
    /// In port order, as the box lists them.
    pub services: Vec<ServiceCoverage>,
    /// Recon up to the box's current phase; later phases aren't due yet.
    pub phases: Vec<PhaseCoverage>,
}

/// Steps of `playbooks` still todo in `note`'s progress.
fn tally<'a>(vault: &Vault, note: &str, playbooks: impl Iterator<Item = &'a Playbook>) -> Tally {
    let states = read_progress(vault, note).states;
    let mut t = Tally::default();
    for pb in playbooks {
        t.playbooks += 1;
        t.steps += pb.steps.len();
        for s in &pb.steps {
            if states.get(&format!("{}_{}", pb.id, s.id)).copied().unwrap_or(StepState::Todo) == StepState::Todo {
                t.untried.push(Untried { playbook: pb.title.clone(), ask: s.ask.clone() });
            }
        }
    }
    t
}

pub(super) fn coverage(vault: &Vault, bx: &BoxView, all: &[Playbook]) -> Coverage {
    let m = &bx.meta;
    let services = bx
        .services
        .iter()
        .map(|s| ServiceCoverage {
            path: s.path.clone(),
            port: s.port,
            proto: s.proto.clone(),
            service: s.service.clone(),
            tally: tally(vault, &s.path, all.iter().filter(|pb| pb.applies_to_service(s))),
        })
        .collect();
    let phases = Phase::ALL
        .iter()
        .take_while(|p| **p != m.phase)
        .chain(std::iter::once(&m.phase))
        .map(|&phase| {
            let tally = tally(vault, &bx.notes, all.iter().filter(|pb| pb.applies_to_phase(phase, m.os)));
            let current = phase == m.phase;
            let skipped = !current && tally.steps > 0 && tally.untried.len() == tally.steps;
            PhaseCoverage { phase, current, skipped, tally }
        })
        .collect();
    Coverage { services, phases }
}
