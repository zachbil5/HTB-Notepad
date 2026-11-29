//! Adding the starter playbooks' `hint:` lines to playbooks a vault already
//! has (starter files are only written where none exists, so older vaults
//! would never see them). Only steps with no hints of their own change, and
//! only by inserting lines. Not here: parsing hints (parse.rs) or showing and
//! counting them (guide.rs, progress.rs).

use crate::error::Result;
use crate::starter;
use crate::vault::Vault;

use super::parse::{load_all, parse};

/// Returns how many steps got hints.
pub fn add_starter_hints(vault: &Vault) -> Result<usize> {
    let (mine, _) = load_all(vault);
    let mut total = 0;
    for (path, content) in starter::playbooks() {
        let Ok(starter) = parse(path, content) else { continue };
        // Matched by playbook id and step id, so a renamed file still matches
        // and a reworded question (your own step now) is left alone.
        let Some(pb) = mine.iter().find(|p| p.id == starter.id) else { continue };
        let mut inserts: Vec<(usize, Vec<String>)> = pb
            .steps
            .iter()
            .filter(|s| s.hints.is_empty())
            .filter_map(|s| {
                let from = starter.steps.iter().find(|t| t.id == s.id && !t.hints.is_empty())?;
                Some((s.meta_end, from.hints.iter().map(|h| format!("hint: {h}")).collect()))
            })
            .collect();
        if inserts.is_empty() {
            continue;
        }
        let doc = vault.read_note(&pb.path)?;
        // Split on '\n' alone, not `lines()`, so every line keeps its exact
        // bytes: a CRLF playbook keeps its '\r's (and any stray ones), and
        // rejoining gives back the original text plus the new lines.
        // New lines use the file's own line ending.
        let cr = if doc.contains("\r\n") { "\r" } else { "" };
        let mut lines: Vec<String> = doc.split('\n').map(str::to_string).collect();
        if doc.ends_with('\n') {
            lines.pop(); // the empty piece after the final '\n'
        } else if let Some(last) = lines.last_mut() {
            last.push_str(cr); // the last line gets an ending like the rest
        }
        // Bottom first, so earlier line numbers stay valid.
        inserts.sort_by_key(|a| std::cmp::Reverse(a.0));
        for (at, hint_lines) in &inserts {
            let at = (*at).min(lines.len());
            lines.splice(at..at, hint_lines.iter().map(|h| format!("{h}{cr}")));
        }
        let mut out = lines.join("\n");
        out.push('\n');
        vault.write_note(&pb.path, &out)?;
        total += inserts.len();
    }
    Ok(total)
}
