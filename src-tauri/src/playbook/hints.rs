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
        let mut lines: Vec<String> = doc.lines().map(str::to_string).collect();
        // Bottom first, so earlier line numbers stay valid.
        inserts.sort_by_key(|a| std::cmp::Reverse(a.0));
        for (at, hint_lines) in &inserts {
            let at = (*at).min(lines.len());
            lines.splice(at..at, hint_lines.iter().cloned());
        }
        let mut out = lines.join("\n");
        out.push('\n');
        vault.write_note(&pb.path, &out)?;
        total += inserts.len();
    }
    Ok(total)
}
