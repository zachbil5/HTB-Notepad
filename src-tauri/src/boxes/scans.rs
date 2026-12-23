//! Raw output notes in a box's `scans/` folder: imported nmap output and
//! other tools' evidence (docs/features.md#tool-output-as-evidence). Callers build the note; this only
//! picks a free name and writes it.

use crate::clock::Moment;
use crate::error::{AppError, Result};
use crate::vault::Vault;

/// How many same-minute notes with one label are numbered before giving up.
const MAX_SAME_MINUTE: usize = 50;

/// Write `doc` as `boxes/<Name>/scans/<stamp>-<label>.md` (or `-2`, `-3`…
/// when that name is taken), creating `scans/` if needed. Returns its path.
/// `label` must already be a safe file-name part.
pub fn save_scan_note(vault: &Vault, box_name: &str, stamp: &Moment, label: &str, doc: &str) -> Result<String> {
    let scans = format!("boxes/{box_name}/scans");
    if !vault.dir_exists(&scans) {
        vault.create_folder(&format!("boxes/{box_name}"), "scans")?;
    }
    let base = format!("{scans}/{}-{label}", stamp.file_stamp());
    for n in 1..=MAX_SAME_MINUTE {
        let path = if n == 1 { format!("{base}.md") } else { format!("{base}-{n}.md") };
        match vault.create_file(&path, doc) {
            Ok(()) => return Ok(path),
            Err(AppError::Exists(_)) => continue,
            Err(e) => return Err(e),
        }
    }
    Err(AppError::Exists(format!("{base}: too many notes this minute")))
}
