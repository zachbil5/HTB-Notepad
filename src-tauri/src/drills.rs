//! Recall drills (docs/features.md#recall-drills): short spaced-recall sessions between boxes
//! from two decks, the built-in ports & services cards and your own
//! technique notes. Only `drills.md` (the schedule) is ever written.
//!
//! - `ports`: the built-in deck
//! - `techniques`: cards from `techniques/` notes
//! - `schedule`: when each card is next due

mod ports;
mod schedule;
mod techniques;
#[cfg(test)]
mod tests;

use serde::Serialize;

use crate::error::{AppError, Result};
use crate::vault::Vault;

pub use schedule::Grade;
use schedule::Due;

/// New cards per session, so a big deck doesn't arrive all at once.
const NEW_PER_SESSION: usize = 8;
/// Cards per session: about five minutes.
const SESSION_CARDS: usize = 20;

pub const DECK_PORTS: &str = "ports";
pub const DECK_TECHNIQUES: &str = "techniques";

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Field {
    pub label: &'static str,
    pub text: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Card {
    pub id: String,
    pub front: String,
    /// What to recall, e.g. "service, first move and control".
    pub prompt: &'static str,
    pub back: Vec<Field>,
    /// The note behind a technique card.
    pub path: Option<String>,
    /// Never reviewed before.
    pub new: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeckInfo {
    pub id: &'static str,
    pub title: &'static str,
    pub total: usize,
    /// Reviewed before and due today or earlier.
    pub due: usize,
    /// Never reviewed.
    pub new: usize,
    /// Cards a session would show now (0: all caught up).
    pub session: usize,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Drill {
    pub decks: Vec<DeckInfo>,
    /// Technique notes with nothing written yet (not cards until they are).
    pub unwritten: usize,
    /// Reviewed cards due today or earlier, across decks (the sidebar badge).
    pub due: usize,
    /// Days in a row you drilled (docs/features.md#recall-drills), and whether today is one.
    pub streak: u32,
    pub drilled_today: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Graded {
    /// The date the card is next due.
    pub due: String,
    pub interval: u32,
}

fn port_cards() -> Vec<Card> {
    ports::PORTS
        .iter()
        .map(|p| Card {
            id: ports::card_id(p),
            front: format!("{}/{}", p.port, p.proto),
            prompt: "Service, first move and the control it maps to",
            back: vec![
                Field { label: "Service", text: format!("{}: {}", p.service, p.what) },
                Field { label: "First move", text: p.first_move.into() },
                Field { label: "Control", text: format!("{} {}. {}", p.control.0, p.control.1, p.why) },
            ],
            path: None,
            new: true,
        })
        .collect()
}

fn technique_cards(vault: &Vault) -> (Vec<Card>, usize) {
    let (cards, unwritten) = techniques::cards(vault);
    let cards = cards
        .into_iter()
        .map(|t| {
            let mut back = Vec::new();
            if !t.what.is_empty() {
                back.push(Field { label: "What it is", text: t.what });
            }
            if !t.when.is_empty() {
                back.push(Field { label: "When to use it", text: t.when });
            }
            Card { id: t.id, front: t.title, prompt: "What it is, and when you'd use it", back, path: Some(t.path), new: true }
        })
        .collect();
    (cards, unwritten)
}

fn deck(vault: &Vault, id: &str) -> Result<Vec<Card>> {
    match id {
        DECK_PORTS => Ok(port_cards()),
        DECK_TECHNIQUES => Ok(technique_cards(vault).0),
        _ => Err(AppError::Rejected(format!("no deck {id:?}"))),
    }
}

fn is_due(d: &Due, today: &str) -> bool {
    d.date.as_str() <= today // both YYYY-MM-DD
}

pub fn overview(vault: &Vault, today: &str) -> Drill {
    let sched = schedule::read(vault);
    let info = |id, title, cards: &[Card]| {
        let due = cards.iter().filter(|c| sched.get(&c.id).is_some_and(|d| is_due(d, today))).count();
        let new = cards.iter().filter(|c| !sched.contains_key(&c.id)).count();
        DeckInfo { id, title, total: cards.len(), due, new, session: (due + new.min(NEW_PER_SESSION)).min(SESSION_CARDS) }
    };
    let (techniques, unwritten) = technique_cards(vault);
    let decks = vec![info(DECK_PORTS, "Ports & services", &port_cards()), info(DECK_TECHNIQUES, "My techniques", &techniques)];
    let (streak, drilled_today) = schedule::streak(&schedule::days(vault), today);
    Drill { due: decks.iter().map(|d| d.due).sum(), decks, unwritten, streak, drilled_today }
}

/// Today's cards from one deck: due cards first (longest overdue first),
/// then a few new ones, at most `SESSION_CARDS`.
pub fn session(vault: &Vault, deck_id: &str, today: &str) -> Result<Vec<Card>> {
    let sched = schedule::read(vault);
    let mut due: Vec<(String, Card)> = Vec::new();
    let mut new: Vec<Card> = Vec::new();
    for mut c in deck(vault, deck_id)? {
        match sched.get(&c.id) {
            Some(d) if is_due(d, today) => {
                c.new = false;
                due.push((d.date.clone(), c));
            }
            Some(_) => {}
            None => new.push(c),
        }
    }
    due.sort_by(|a, b| a.0.cmp(&b.0));
    let mut out: Vec<Card> = due.into_iter().map(|(_, c)| c).collect();
    out.extend(new.into_iter().take(NEW_PER_SESSION));
    out.truncate(SESSION_CARDS);
    Ok(out)
}

/// Whether any card was ever graded (the getting-started checklist).
pub fn has_reviews(vault: &Vault) -> bool {
    !schedule::read(vault).is_empty()
}

/// Record how well a card was recalled. Only cards in a deck can be graded,
/// so the schedule never gains stray entries.
pub fn grade(vault: &Vault, id: &str, grade: Grade, today: &str) -> Result<Graded> {
    let known = |deck_id| deck(vault, deck_id).is_ok_and(|cards| cards.iter().any(|c| c.id == id));
    if !known(DECK_PORTS) && !known(DECK_TECHNIQUES) {
        return Err(AppError::NotFound(format!("drill card {id}")));
    }
    let d = schedule::grade(vault, id, grade, today)?;
    Ok(Graded { due: d.date, interval: d.interval })
}
