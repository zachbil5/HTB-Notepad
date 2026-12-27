//! The folder tree shown in the sidebar: notes and folders only, no links,
//! hidden files or temp files, with depth and size caps.

use std::fs;
use std::path::Path;

use serde::Serialize;

use crate::error::Result;
use crate::validate::validate_component;

use super::path::{is_link, is_md, join_rel};

pub(super) const MAX_DEPTH: usize = 24;
pub(super) const MAX_ENTRIES: usize = 20_000;

#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Entry {
    Dir {
        name: String,
        path: String,
        /// Folder holds a box workspace (contains box.md).
        #[serde(rename = "isBox")]
        is_box: bool,
        children: Vec<Entry>,
    },
    File {
        name: String,
        path: String,
    },
}

pub(super) fn walk(dir: &Path, prefix: &str, depth: usize, count: &mut usize) -> Result<Vec<Entry>> {
    let mut out = Vec::new();
    if depth > MAX_DEPTH {
        return Ok(out);
    }
    for ent in fs::read_dir(dir)? {
        let ent = ent?;
        let Ok(name) = ent.file_name().into_string() else { continue };
        if validate_component(&name).is_err() {
            continue; // hidden (.git, .index, temp files) or unsafe names
        }
        // DirEntry::metadata does not follow links on Windows.
        let Ok(meta) = ent.metadata() else { continue };
        if is_link(&meta) {
            continue;
        }
        *count += 1;
        if *count > MAX_ENTRIES {
            break;
        }
        let path = join_rel(prefix, &name);
        if meta.is_dir() {
            let dir = ent.path();
            let is_box = fs::symlink_metadata(dir.join("box.md")).is_ok_and(|m| m.is_file());
            let children = walk(&dir, &path, depth + 1, count)?;
            out.push(Entry::Dir { name, path, is_box, children });
        } else if meta.is_file() && is_md(&name) {
            out.push(Entry::File { name, path });
        }
    }
    out.sort_by(|a, b| {
        let key = |e: &Entry| match e {
            Entry::Dir { name, .. } => (0, name.to_lowercase()),
            Entry::File { name, .. } => (1, name.to_lowercase()),
        };
        key(a).cmp(&key(b))
    });
    Ok(out)
}
