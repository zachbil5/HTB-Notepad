//! The independence metric (docs/features.md#independence-metric): finished playbook steps solved
//! cold vs with hints, vault-wide and per box, oldest box first, so the
//! Summary can show whether you need less help over time. Pure. Not here:
//! recording reveals (playbook/progress.rs) or counting them per playbook
//! (playbook/usage.rs).

use serde::Serialize;

use crate::clock::epoch_seconds;
use crate::usage::BoxUsage;

#[derive(Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BoxIndependence {
    pub name: String,
    pub created: Option<String>,
    /// Finished steps with a hint ladder, solved without a hint.
    pub cold: usize,
    /// Finished steps with a hint ladder that needed one or more rungs.
    pub hinted: usize,
    /// Rungs revealed on the box, finished steps or not.
    pub hints: usize,
}

#[derive(Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Independence {
    pub cold: usize,
    pub hinted: usize,
    pub hints: usize,
    /// Boxes with any finished ladder step or revealed rung, oldest first
    /// (boxes without a readable creation time last, by name).
    pub boxes: Vec<BoxIndependence>,
}

pub(super) fn rollup(usages: &[BoxUsage]) -> Independence {
    let mut boxes: Vec<BoxIndependence> = usages
        .iter()
        .map(|u| {
            let mut b = BoxIndependence { name: u.meta.name.clone(), created: u.meta.created.clone(), ..Default::default() };
            for p in &u.playbooks {
                b.cold += p.cold;
                b.hinted += p.hinted;
                b.hints += p.hints;
            }
            b
        })
        .filter(|b| b.cold + b.hinted + b.hints > 0)
        .collect();
    // None sorts after every time, so unreadable dates go last.
    let when = |b: &BoxIndependence| b.created.as_deref().and_then(epoch_seconds).map_or((1, 0), |s| (0, s));
    boxes.sort_by(|a, b| when(a).cmp(&when(b)).then_with(|| a.name.cmp(&b.name)));
    Independence {
        cold: boxes.iter().map(|b| b.cold).sum(),
        hinted: boxes.iter().map(|b| b.hinted).sum(),
        hints: boxes.iter().map(|b| b.hints).sum(),
        boxes,
    }
}
