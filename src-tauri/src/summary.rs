//! The Summary view: every box's usage rolled up into vault-wide stats and
//! breakdowns (owned counts and times, difficulty/OS/phase, techniques,
//! playbooks and the steps that found things, services, loot and timeline
//! totals, and the independence metric from hint use). `summarize` is pure;
//! `vault_summary` gathers its input. Not here: what one box used (usage.rs)
//! or how anything is stored.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::boxes::{self, BoxMeta, Difficulty, Os, Phase, TimelineTally};
use crate::clock::{format_minutes, minutes_between};
use crate::index::TechniqueUsage;
use crate::usage::{self, BoxUsage, TechniqueRef};
use crate::vault::Vault;

mod independence;
pub use independence::Independence;

/// How many of the long lists to keep (the rest is noise on one screen).
const TOP_STEPS: usize = 10;
const TOP_SERVICES: usize = 12;

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Count {
    pub label: String,
    pub count: usize,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TimeStats {
    /// Boxes with a readable time for this milestone.
    pub owned: usize,
    pub median: Option<String>,
    pub fastest: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BoxRow {
    pub meta: BoxMeta,
    pub time_to_user: Option<String>,
    pub time_to_root: Option<String>,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TechniqueCount {
    pub path: String,
    pub title: String,
    pub boxes: usize,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybookTotal {
    pub id: String,
    pub title: String,
    pub path: String,
    /// Boxes with at least one marked step in it.
    pub boxes: usize,
    pub done: usize,
    pub found: usize,
    pub skipped: usize,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StepCount {
    pub playbook: String,
    pub ask: String,
    pub found: usize,
}

#[derive(Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LootTotals {
    pub credentials: usize,
    pub users: usize,
    pub hashes: usize,
    pub cracked: usize,
    pub user_flags: usize,
    pub root_flags: usize,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub boxes: Vec<BoxRow>,
    /// Boxes whose box.md couldn't be read: (name, error).
    pub broken: Vec<(String, String)>,
    pub user_owned: usize,
    pub root_owned: usize,
    pub retired: usize,
    pub time_to_user: TimeStats,
    pub time_to_root: TimeStats,
    /// Every choice in its fixed order, zeros included, so rows never move.
    pub by_difficulty: Vec<Count>,
    pub by_os: Vec<Count>,
    pub by_phase: Vec<Count>,
    /// Techniques linked from at least one box, most used first.
    pub techniques: Vec<TechniqueCount>,
    pub unused_techniques: Vec<TechniqueRef>,
    pub playbooks: Vec<PlaybookTotal>,
    /// The steps marked found most often.
    pub productive_steps: Vec<StepCount>,
    /// Service names seen most often across boxes.
    pub services: Vec<Count>,
    pub loot: LootTotals,
    pub timeline: TimelineTally,
    /// Steps solved cold vs with hints, and the per-box trend (docs/features.md#independence-metric).
    pub independence: Independence,
}

fn time_stats(mut mins: Vec<i64>) -> TimeStats {
    mins.sort_unstable();
    TimeStats {
        owned: mins.len(),
        median: mins.get(mins.len() / 2).map(|m| format_minutes(*m)),
        fastest: mins.first().map(|m| format_minutes(*m)),
    }
}

fn counts<T: Copy + PartialEq>(all: &[T], label: impl Fn(T) -> &'static str, values: impl Iterator<Item = T>) -> Vec<Count> {
    let values: Vec<T> = values.collect();
    all.iter().map(|c| Count { label: label(*c).to_string(), count: values.iter().filter(|v| *v == c).count() }).collect()
}

/// Most frequent first, then by label; at most `top`.
fn ranked(map: BTreeMap<String, usize>, top: usize) -> Vec<Count> {
    let mut v: Vec<Count> = map.into_iter().map(|(label, count)| Count { label, count }).collect();
    v.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.label.cmp(&b.label)));
    v.truncate(top);
    v
}

/// Roll every box's usage into the summary (pure: no I/O).
pub fn summarize(usages: Vec<BoxUsage>, broken: Vec<(String, String)>, techniques: &[TechniqueUsage]) -> Summary {
    let since_created = |m: &BoxMeta, at: &Option<String>| Some(minutes_between(m.created.as_deref()?, at.as_deref()?)).flatten();
    let user_mins: Vec<i64> = usages.iter().filter_map(|u| since_created(&u.meta, &u.meta.user_owned)).collect();
    let root_mins: Vec<i64> = usages.iter().filter_map(|u| since_created(&u.meta, &u.meta.root_owned)).collect();

    let mut playbooks: Vec<PlaybookTotal> = Vec::new();
    let mut steps: BTreeMap<(String, String), usize> = BTreeMap::new();
    let mut services: BTreeMap<String, usize> = BTreeMap::new();
    let mut loot = LootTotals::default();
    let mut timeline = TimelineTally::default();
    for u in &usages {
        for p in &u.playbooks {
            let total = match playbooks.iter().position(|t| t.id == p.id) {
                Some(i) => &mut playbooks[i],
                None => {
                    playbooks.push(PlaybookTotal {
                        id: p.id.clone(),
                        title: p.title.clone(),
                        path: p.path.clone(),
                        boxes: 0,
                        done: 0,
                        found: 0,
                        skipped: 0,
                    });
                    playbooks.last_mut().expect("just pushed")
                }
            };
            total.boxes += 1;
            total.done += p.done;
            total.found += p.found;
            total.skipped += p.skipped;
            for ask in &p.found_asks {
                *steps.entry((p.title.clone(), ask.clone())).or_default() += 1;
            }
        }
        // One count per box, however many ports run the same service.
        let mut seen: Vec<&str> = u.services.iter().map(|s| s.service.as_str()).filter(|s| !s.is_empty()).collect();
        seen.sort_unstable();
        seen.dedup();
        for s in seen {
            *services.entry(s.to_string()).or_default() += 1;
        }
        loot.credentials += u.loot.credentials;
        loot.users += u.loot.users;
        loot.hashes += u.loot.hashes;
        loot.cracked += u.loot.cracked;
        loot.user_flags += usize::from(u.loot.user_flag);
        loot.root_flags += usize::from(u.loot.root_flag);
        timeline.entries += u.timeline.entries;
        timeline.leads += u.timeline.leads;
        timeline.dead_ends += u.timeline.dead_ends;
    }
    playbooks.sort_by(|a, b| b.boxes.cmp(&a.boxes).then_with(|| b.found.cmp(&a.found)).then_with(|| a.title.cmp(&b.title)));
    let mut productive_steps: Vec<StepCount> =
        steps.into_iter().map(|((playbook, ask), found)| StepCount { playbook, ask, found }).collect();
    productive_steps.sort_by(|a, b| b.found.cmp(&a.found).then_with(|| a.playbook.cmp(&b.playbook)).then_with(|| a.ask.cmp(&b.ask)));
    productive_steps.truncate(TOP_STEPS);

    // The index's technique usage is already sorted by box count, then title.
    let (used, unused): (Vec<&TechniqueUsage>, Vec<&TechniqueUsage>) = techniques.iter().partition(|t| !t.boxes.is_empty());
    let metas = || usages.iter().map(|u| &u.meta);
    let independence = independence::rollup(&usages);

    Summary {
        user_owned: metas().filter(|m| m.user_owned.is_some()).count(),
        root_owned: metas().filter(|m| m.root_owned.is_some()).count(),
        retired: metas().filter(|m| m.retired).count(),
        time_to_user: time_stats(user_mins),
        time_to_root: time_stats(root_mins),
        by_difficulty: counts(Difficulty::ALL, Difficulty::as_str, metas().map(|m| m.difficulty)),
        by_os: counts(Os::ALL, Os::as_str, metas().map(|m| m.os)),
        by_phase: counts(Phase::ALL, Phase::as_str, metas().map(|m| m.phase)),
        techniques: used.iter().map(|t| TechniqueCount { path: t.path.clone(), title: t.title.clone(), boxes: t.boxes.len() }).collect(),
        unused_techniques: unused.iter().map(|t| TechniqueRef { path: t.path.clone(), title: t.title.clone() }).collect(),
        playbooks,
        productive_steps,
        services: ranked(services, TOP_SERVICES),
        loot,
        timeline,
        independence,
        broken,
        boxes: usages
            .into_iter()
            .map(|u| BoxRow {
                time_to_user: u.meta.user_owned.as_deref().and_then(|t| crate::clock::elapsed(u.meta.created.as_deref()?, t)),
                time_to_root: u.meta.root_owned.as_deref().and_then(|t| crate::clock::elapsed(u.meta.created.as_deref()?, t)),
                meta: u.meta,
            })
            .collect(),
    }
}

/// Every box's usage (unreadable boxes listed as broken), summarized.
pub fn vault_summary(vault: &Vault, techniques: &[TechniqueUsage]) -> Summary {
    let (mut usages, mut broken) = (Vec::new(), Vec::new());
    for name in boxes::list_names(vault) {
        match usage::box_usage(vault, techniques, &name) {
            Ok(u) => usages.push(u),
            Err(e) => broken.push((name, e.to_string())),
        }
    }
    summarize(usages, broken, techniques)
}

#[cfg(test)]
mod tests;
