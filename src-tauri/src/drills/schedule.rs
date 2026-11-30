//! When each drill card is next due (DESIGN §5.11): a grade sets the next
//! interval in days, stored in `drills.md` at the vault root as
//! `card-id: "YYYY-MM-DD N"` (due date, interval) under `cards:`. The file
//! is plain markdown; deleting a line resets that card. The interval rule
//! is pure (`next_interval`). Not here: what the cards say (ports.rs,
//! techniques.rs).

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::clock;
use crate::error::{AppError, Result};
use crate::frontmatter::{self, Frontmatter, Value};
use crate::vault::Vault;

pub const SCHEDULE_PATH: &str = "drills.md";
/// The longest gap between reviews.
const MAX_INTERVAL: u32 = 180;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Grade {
    /// Didn't recall it: back today.
    Again,
    Hard,
    Good,
    Easy,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Due {
    pub date: String,
    pub interval: u32,
}

/// Days until the card comes back. Again → today; Hard keeps the gap (at
/// least a day); Good doubles it; Easy triples it (at least four days).
pub fn next_interval(interval: u32, grade: Grade) -> u32 {
    let n = match grade {
        Grade::Again => 0,
        Grade::Hard => interval.max(1),
        Grade::Good => (interval * 2).max(1),
        Grade::Easy => (interval * 3).max(4),
    };
    n.min(MAX_INTERVAL)
}

fn parse_due(v: &str) -> Option<Due> {
    let (date, n) = v.trim().split_once(' ')?;
    clock::add_days(date, 0)?; // a real date
    Some(Due { date: date.to_string(), interval: n.trim().parse().ok()? })
}

/// Every scheduled card. A missing or unreadable file is an empty schedule;
/// unreadable entries are skipped (the card is just new again).
pub fn read(vault: &Vault) -> BTreeMap<String, Due> {
    let Ok(doc) = vault.read_note(SCHEDULE_PATH) else { return BTreeMap::new() };
    let Ok((Some(fm), _)) = frontmatter::split(&doc) else { return BTreeMap::new() };
    match fm.get("cards") {
        Some(Value::Map(m)) => m.iter().filter_map(|(k, v)| Some((k.clone(), parse_due(v)?))).collect(),
        _ => BTreeMap::new(),
    }
}

const BODY: &str = "# Drill schedule\n\nWhen each drill card is next due, and its interval in days. The Drill view writes this; delete a line to reset that card.\n";

/// Record a grade for `id` given `today`; returns when it's next due.
pub fn grade(vault: &Vault, id: &str, grade: Grade, today: &str) -> Result<Due> {
    let doc = match vault.read_note(SCHEDULE_PATH) {
        Ok(d) => d,
        Err(AppError::NotFound(_)) => String::new(),
        Err(e) => return Err(e),
    };
    let (fm, body) = frontmatter::split(&doc).map_err(|e| AppError::Rejected(format!("{SCHEDULE_PATH}: {e}")))?;
    let mut fm = fm.unwrap_or_else(|| {
        let mut f = Frontmatter::default();
        f.set("type", Value::Scalar("drills".into()));
        f
    });
    let mut cards = match fm.get("cards") {
        Some(Value::Map(m)) => m.clone(),
        _ => Vec::new(),
    };
    let interval = cards.iter().find(|(k, _)| k == id).and_then(|(_, v)| parse_due(v)).map_or(0, |d| d.interval);
    let n = next_interval(interval, grade);
    let date = clock::add_days(today, n.into()).ok_or_else(|| AppError::Other(format!("bad date {today}")))?;
    let due = Due { date, interval: n };
    let value = format!("{} {}", due.date, due.interval);
    match cards.iter_mut().find(|(k, _)| k == id) {
        Some(entry) => entry.1 = value,
        None => cards.push((id.to_string(), value)),
    }
    fm.set("cards", Value::Map(cards));
    let body = if body.trim().is_empty() { BODY } else { body };
    let out = format!("{}{}", frontmatter::serialize(&fm), body);
    if doc.is_empty() { vault.create_file(SCHEDULE_PATH, &out)? } else { vault.write_note(SCHEDULE_PATH, &out)? }
    Ok(due)
}
