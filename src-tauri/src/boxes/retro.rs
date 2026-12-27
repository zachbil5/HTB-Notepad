//! The retrospective note, created once when a box enters the Retro phase
//! and pre-filled with its numbers (docs/features.md#retrospective), and reading the lessons
//! listed under its "Playbook changes" heading (docs/features.md#lessons-into-playbooks).

use crate::clock;
use crate::error::Result;
use crate::markdown::{self, CodeBlocks};
use crate::starter;
use crate::text;
use crate::vault::Vault;

use super::model::{paths, BoxMeta};
use super::services;

const RETRO_TEMPLATE_PATH: &str = "templates/retrospective.md";

/// Create retro.md (once) with the box's numbers filled in.
pub(super) fn ensure_retro(vault: &Vault, meta: &BoxMeta) -> Result<bool> {
    let p = paths(&meta.name);
    if vault.file_exists(&p.retro) {
        return Ok(false);
    }
    let timeline = vault.read_note(&p.timeline).unwrap_or_default();
    let tally = super::timeline::tally(&timeline);
    let since = |t: &Option<String>| match (&meta.created, t) {
        (Some(c), Some(t)) => clock::elapsed(c, t).unwrap_or_else(|| "—".into()),
        (_, Some(_)) => "—".into(),
        _ => "not yet".into(),
    };
    let services: Vec<String> = services::list(vault, &meta.name).iter().map(|s| format!("{}/{} {}", s.port, s.proto, s.service)).collect();
    let started = meta.created.as_deref().and_then(|c| c.get(..10)).unwrap_or("—");
    let template = vault.read_note(RETRO_TEMPLATE_PATH).unwrap_or_else(|_| starter::RETROSPECTIVE.to_string());
    let doc = template
        .replace("{{NAME}}", &meta.name)
        .replace("{{STARTED}}", started)
        .replace("{{USER_TIME}}", &since(&meta.user_owned))
        .replace("{{ROOT_TIME}}", &since(&meta.root_owned))
        .replace("{{LEADS}}", &tally.leads.to_string())
        // Retro templates written before leads were called that.
        .replace("{{FINDINGS}}", &tally.leads.to_string())
        .replace("{{DEAD_ENDS}}", &tally.dead_ends.to_string())
        .replace("{{SERVICES}}", &if services.is_empty() { "none imported".to_string() } else { services.join(", ") });
    vault.create_file(&p.retro, &doc)?;
    Ok(true)
}

/// The retrospective heading whose list items are lessons for the playbooks.
const PLAYBOOK_CHANGES: &str = "Playbook changes";
/// Longest lesson kept: it becomes a step's question or a hint.
pub const MAX_LESSON_CHARS: usize = 200;

/// The list items under `## Playbook changes`, each cleaned to one line, in
/// order, without duplicates. Prose there is a prompt, not a lesson, and
/// code blocks and nested headings are skipped. Pure.
pub fn playbook_changes(doc: &str) -> Vec<String> {
    let mut code = CodeBlocks::default();
    let mut inside = false;
    let mut out: Vec<String> = Vec::new();
    for line in doc.lines() {
        if code.in_code(line) {
            continue;
        }
        if let Some((level, h)) = markdown::heading(line) {
            if level <= 2 {
                inside = level == 2 && h.trim().eq_ignore_ascii_case(PLAYBOOK_CHANGES);
            }
            continue;
        }
        if !inside {
            continue;
        }
        let Some(item) = list_item(line.trim_start()) else { continue };
        let item = item.strip_prefix("[ ] ").or_else(|| item.strip_prefix("[x] ")).unwrap_or(item);
        let lesson = text::collapse_whitespace(&text::one_line(item, MAX_LESSON_CHARS));
        // "[[ ]]" is the template's empty wikilink placeholder.
        if !lesson.is_empty() && lesson != "[[ ]]" && !out.contains(&lesson) {
            out.push(lesson);
        }
    }
    out
}

/// The text of a `-`, `*`, `+` or `1.` list item.
fn list_item(t: &str) -> Option<&str> {
    if let Some(rest) = t.strip_prefix("- ").or_else(|| t.strip_prefix("* ")).or_else(|| t.strip_prefix("+ ")) {
        return Some(rest);
    }
    let digits = t.chars().take_while(char::is_ascii_digit).count();
    (1..=3).contains(&digits).then(|| t[digits..].strip_prefix(". ").or_else(|| t[digits..].strip_prefix(") "))).flatten()
}
