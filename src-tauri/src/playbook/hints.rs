//! Adding the starter playbooks' `hint:` lines to playbooks a vault already
//! has (starter files are only written where none exists, so older vaults
//! would never see them). Only steps with no hints of their own change, and
//! only by inserting lines. Not here: parsing hints (parse.rs) or showing and
//! counting them (guide.rs, progress.rs).

use crate::error::Result;
use crate::starter;
use crate::vault::Vault;

use crate::lines::insert_lines;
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
        let inserts: Vec<(usize, Vec<String>)> = pb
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
        let n = inserts.len();
        vault.write_note(&pb.path, &insert_lines(&doc, inserts))?;
        total += n;
    }
    Ok(total)
}
