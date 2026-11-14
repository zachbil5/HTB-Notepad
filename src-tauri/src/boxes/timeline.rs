//! The box timeline: dated entries appended to timeline.md. The app only
//! ever appends; you can still edit the file by hand.

use serde::Serialize;

use crate::clock;
use crate::error::{AppError, Result};
use crate::markdown::fenced;
use crate::text::sanitize;
use crate::vault::Vault;

use super::model::{LogKind, Phase};
use super::store::get;

const MAX_ENTRY_BYTES: usize = 256 * 1024;

/// How many entries a timeline has, and how many are findings or dead ends.
#[derive(Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TimelineTally {
    pub entries: usize,
    pub findings: usize,
    pub dead_ends: usize,
}

/// Count the `### <time> · <phase> · <kind>` headings that `entry` writes.
pub fn tally(doc: &str) -> TimelineTally {
    let mut t = TimelineTally::default();
    for line in doc.lines() {
        let Some(rest) = line.strip_prefix("### ") else { continue };
        let parts: Vec<&str> = rest.split(" · ").collect();
        let [_, phase, kind] = parts.as_slice() else { continue };
        if Phase::ALL.iter().all(|p| p.as_str() != phase.trim()) {
            continue;
        }
        t.entries += 1;
        let kind = kind.trim();
        if kind == LogKind::Finding.heading() {
            t.findings += 1;
        } else if kind == LogKind::DeadEnd.heading() {
            t.dead_ends += 1;
        }
    }
    t
}

pub fn entry(phase: Phase, kind: &str, body: &str) -> String {
    format!("### {} · {} · {}\n\n{}\n\n", clock::Moment::now().minute(), phase.as_str(), kind, body.trim_end())
}

pub fn append(vault: &Vault, timeline: &str, name: &str, entry: &str) -> Result<()> {
    let mut doc = match vault.read_note(timeline) {
        Ok(d) => d,
        Err(AppError::NotFound(_)) => format!("# {name} · Timeline\n\n"),
        Err(e) => return Err(e),
    };
    if !doc.is_empty() && !doc.ends_with("\n\n") {
        doc.push_str(if doc.ends_with('\n') { "\n" } else { "\n\n" });
    }
    doc.push_str(entry);
    vault.write_note(timeline, &doc)
}

pub fn log(vault: &Vault, name: &str, kind: LogKind, text: &str) -> Result<()> {
    if text.len() > MAX_ENTRY_BYTES {
        return Err(AppError::Rejected(format!("entry is larger than {} KB", MAX_ENTRY_BYTES / 1024)));
    }
    let box_view = get(vault, name)?;
    let clean = sanitize(text);
    let clean = clean.trim_matches('\n').trim_end();
    if clean.trim().is_empty() {
        return Err(AppError::Rejected("nothing to log".into()));
    }
    let body = match kind {
        LogKind::Command => fenced("bash", clean),
        LogKind::Output => fenced("", clean), // plain fence: no misleading syntax colours
        _ => clean.to_string(),
    };
    append(vault, &box_view.timeline, &box_view.meta.name, &entry(box_view.meta.phase, kind.heading(), &body))
}
