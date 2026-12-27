//! Path rules: splitting vault paths and recognising links
//! (docs/security.md#webview-hardening). Every vault path is checked here before it is touched;
//! which names are allowed is `validate::validate_component`.

use std::fs::Metadata;

use crate::error::{AppError, Result};
use crate::validate::validate_component;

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
