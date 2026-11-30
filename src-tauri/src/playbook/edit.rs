//! Saving your own command into a playbook step, changing only that step's
//! code block (every other byte, line endings included, stays as it was).

use crate::error::{AppError, Result};
use crate::markdown;
use crate::text::{is_deceptive, sanitize};
use crate::vault::Vault;

use crate::lines::splice_lines;
use super::parse::load_all;

const MAX_CMD_BYTES: usize = 4096;

/// Save (or clear, with an empty string) the command under a playbook step.
/// Only that step's code block changes; the rest of the file is untouched.
pub fn set_step_command(vault: &Vault, playbook_id: &str, step_id: &str, cmd: &str) -> Result<()> {
    if cmd.len() > MAX_CMD_BYTES {
        return Err(AppError::Rejected(format!("command is longer than {MAX_CMD_BYTES} bytes")));
    }
    let cmd = sanitize(cmd);
    if cmd.chars().any(is_deceptive) {
        return Err(AppError::Rejected("command contains invisible or bidi characters".into()));
    }
    let cmd = cmd.trim_matches('\n').trim_end();
    let (all, _) = load_all(vault);
    let pb = all.iter().find(|p| p.id == playbook_id).ok_or_else(|| AppError::NotFound(format!("playbook {playbook_id}")))?;
    let step = pb.steps.iter().find(|s| s.id == step_id).ok_or_else(|| AppError::NotFound(format!("step {step_id}")))?;

    let doc = vault.read_note(&pb.path)?;
    let block: Vec<String> = if cmd.trim().is_empty() {
        Vec::new()
    } else {
        markdown::fenced("bash", cmd).lines().map(str::to_string).collect()
    };
    // Only that step's block changes, through `splice_lines`, so the rest
    // of the file keeps its bytes and line endings.
    let edit = match step.fence {
        Some((a, b)) => Some((a..b + 1, block)),
        None if !block.is_empty() => {
            let lines: Vec<&str> = doc.lines().collect();
            let last = (step.start..step.end).rev().find(|&i| !lines[i].trim().is_empty()).unwrap_or(step.start);
            let mut insert = vec![String::new()];
            insert.extend(block);
            Some((last + 1..last + 1, insert))
        }
        None => None,
    };
    let Some(edit) = edit else { return Ok(()) };
    vault.write_note(&pb.path, &splice_lines(&doc, vec![edit]))
}
