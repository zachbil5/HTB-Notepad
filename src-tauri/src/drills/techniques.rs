//! The "my techniques" deck (docs/features.md#recall-drills): each note in `techniques/` with
//! something written under "What it is" or "When to use it" is a card, its
//! title on the front and those sections on the back. Notes still empty
//! from the template are counted, not shown. Note text is shown as plain
//! text only. Not here: scheduling (schedule.rs).

use crate::markdown::{self, CodeBlocks};
use crate::playbook::slug;
use crate::text;
use crate::vault::{Vault, TECHNIQUES_DIR};

/// Most of a section shown on a card; the rest is in the note.
const MAX_SECTION_CHARS: usize = 600;

pub struct TechniqueCard {
    pub id: String,
    pub title: String,
    pub path: String,
    pub what: String,
    pub when: String,
}

/// The text under `## <name>` up to the next heading (code blocks kept,
/// blank edges trimmed, capped).
fn section(doc: &str, name: &str) -> String {
    let mut code = CodeBlocks::default();
    let mut inside = false;
    let mut out: Vec<&str> = Vec::new();
    for line in doc.lines() {
        if !code.in_code(line) {
            if let Some((_, h)) = markdown::heading(line) {
                inside = h.trim().eq_ignore_ascii_case(name);
                continue;
            }
        }
        if inside {
            out.push(line);
        }
    }
    let s = text::sanitize(out.join("\n").trim());
    let mut s: String = s.chars().filter(|c| !text::is_deceptive(*c)).take(MAX_SECTION_CHARS + 1).collect();
    if s.chars().count() > MAX_SECTION_CHARS {
        s = s.chars().take(MAX_SECTION_CHARS).collect::<String>() + "…";
    }
    s
}

/// "technique-kerberoasting", from the file name.
pub fn card_id(path: &str) -> String {
    let stem = path.rsplit('/').next().unwrap_or(path).trim_end_matches(".md");
    format!("technique-{}", slug(stem))
}

/// Written technique notes as cards, and how many are still empty.
pub fn cards(vault: &Vault) -> (Vec<TechniqueCard>, usize) {
    let mut cards = Vec::new();
    let mut unwritten = 0;
    for path in vault.list_md(TECHNIQUES_DIR) {
        let Ok(doc) = vault.read_note(&path) else { continue };
        let (what, when) = (section(&doc, "What it is"), section(&doc, "When to use it"));
        if what.is_empty() && when.is_empty() {
            unwritten += 1;
            continue;
        }
        let stem = path.rsplit('/').next().unwrap_or(&path).trim_end_matches(".md");
        let title = doc
            .lines()
            .find_map(|l| markdown::heading(l).filter(|(level, _)| *level == 1).map(|(_, h)| text::one_line(h, 120)))
            .filter(|t| !t.is_empty())
            .unwrap_or_else(|| stem.to_string());
        cards.push(TechniqueCard { id: card_id(&path), title, path, what, when });
    }
    (cards, unwritten)
}
