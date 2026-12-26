//! Path rules: which names are allowed and how links are recognised
//! (docs/security.md#webview-hardening). Every vault path is checked here before it is touched.

use std::fs::Metadata;

use crate::error::{AppError, Result};
use crate::text::is_deceptive;

const MAX_REL_PATH: usize = 1024;

/// Symlinks, junctions and any other reparse point (Windows) are never followed.
pub fn is_link(meta: &Metadata) -> bool {
    if meta.file_type().is_symlink() {
        return true;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
        if meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return true;
        }
    }
    false
}

pub(super) fn is_md(name: &str) -> bool {
    name.to_ascii_lowercase().ends_with(".md")
}

/// Validate a single path component (file or folder name).
pub fn validate_component(c: &str) -> Result<()> {
    let bad = |why: &str| Err(AppError::InvalidPath(format!("{c:?}: {why}")));
    if c.is_empty() {
        return bad("empty name");
    }
    if c.len() > 255 {
        return bad("name too long");
    }
    if c.starts_with('.') {
        return bad("names starting with '.' are reserved");
    }
    if c.starts_with(' ') || c.ends_with(' ') || c.ends_with('.') {
        return bad("leading/trailing spaces or trailing dots are not allowed");
    }
    if c.chars().any(|ch| ch.is_control() || is_deceptive(ch) || "<>:\"/\\|?*".contains(ch)) {
        return bad("contains a forbidden character");
    }
    let stem = c.split('.').next().unwrap_or("").trim_end().to_ascii_uppercase();
    // COM¹-³ / LPT¹-³ (superscript digits) are device names on Windows too.
    let numbered = (stem.starts_with("COM") || stem.starts_with("LPT"))
        && matches!(&stem[3..], "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "\u{b9}" | "\u{b2}" | "\u{b3}");
    let device = numbered || matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$");
    if device {
        return bad("reserved device name");
    }
    Ok(())
}

pub(super) fn split_rel(rel: &str) -> Result<Vec<&str>> {
    if rel.len() > MAX_REL_PATH {
        return Err(AppError::InvalidPath("path too long".into()));
    }
    rel.split('/').map(|c| validate_component(c).map(|_| c)).collect()
}

/// `parent/name`, or just `name` at the vault root.
pub(super) fn join_rel(parent: &str, name: &str) -> String {
    if parent.is_empty() {
        name.to_string()
    } else {
        format!("{parent}/{name}")
    }
}
