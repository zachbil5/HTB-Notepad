//! The open vault: resolving, reading, writing and creating notes and
//! folders through the path rules. Deleting is in trash.rs.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use crate::error::{AppError, Result};

use super::atomic::atomic_write;
use super::path::{is_link, is_md, join_rel, split_rel, validate_component};
use super::tree::{walk, Entry, MAX_DEPTH, MAX_ENTRIES};

pub const MAX_NOTE_BYTES: u64 = 10 * 1024 * 1024;

/// Technique notes; wikilinks to missing notes are created here.
pub const TECHNIQUES_DIR: &str = "techniques";

pub struct Vault {
    root: PathBuf,
}

impl Vault {
    pub fn open(path: &Path) -> Result<Self> {
        let meta = fs::symlink_metadata(path)?;
        if !meta.is_dir() || is_link(&meta) {
            return Err(AppError::Rejected("the vault must be a real folder (not a link)".into()));
        }
        Ok(Self { root: fs::canonicalize(path)? })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn name(&self) -> String {
        self.root.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "Vault".into())
    }

    /// Resolve a vault-relative path. Every existing component is checked so
    /// a link anywhere along the way is refused.
    pub fn resolve(&self, rel: &str) -> Result<PathBuf> {
        let mut p = self.root.clone();
        for c in split_rel(rel)? {
            p.push(c);
            match fs::symlink_metadata(&p) {
                Ok(m) if is_link(&m) => return Err(AppError::Rejected(format!("{rel}: links are not followed"))),
                Ok(_) => {}
                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                Err(e) => return Err(e.into()),
            }
        }
        Ok(p)
    }

    /// Create a file that must not exist yet (vault-relative, .md only).
    pub fn create_file(&self, rel: &str, content: &str) -> Result<()> {
        if !is_md(rel) {
            return Err(AppError::Rejected("only .md notes can be created".into()));
        }
        let p = self.resolve(rel)?;
        let mut f = OpenOptions::new().write(true).create_new(true).open(&p).map_err(|e| match e.kind() {
            io::ErrorKind::AlreadyExists => AppError::Exists(rel.into()),
            _ => e.into(),
        })?;
        f.write_all(content.as_bytes())?;
        f.sync_all()?;
        Ok(())
    }

    /// Vault-relative paths of the .md files directly inside a folder
    /// (no links, no hidden files). A missing folder is an empty list.
    pub fn list_md(&self, rel_dir: &str) -> Vec<String> {
        let Ok(dir) = self.resolve_dir(rel_dir) else { return Vec::new() };
        let Ok(entries) = fs::read_dir(dir) else { return Vec::new() };
        let mut out: Vec<String> = entries
            .flatten()
            .take(MAX_ENTRIES)
            .filter_map(|e| {
                let name = e.file_name().into_string().ok()?;
                validate_component(&name).ok()?;
                let meta = e.metadata().ok()?;
                (meta.is_file() && !is_link(&meta) && is_md(&name)).then(|| join_rel(rel_dir, &name))
            })
            .collect();
        out.sort();
        out
    }

    /// Every note in the vault with its modification time (ms) and size, for
    /// the search index. Same rules as the tree: no links, no hidden folders.
    pub fn md_files(&self) -> Vec<(String, i64, i64)> {
        fn visit(dir: &Path, prefix: &str, depth: usize, out: &mut Vec<(String, i64, i64)>) {
            if depth > MAX_DEPTH || out.len() >= MAX_ENTRIES {
                return;
            }
            let Ok(entries) = fs::read_dir(dir) else { return };
            for ent in entries.flatten() {
                let Ok(name) = ent.file_name().into_string() else { continue };
                if validate_component(&name).is_err() {
                    continue;
                }
                let Ok(meta) = ent.metadata() else { continue };
                if is_link(&meta) {
                    continue;
                }
                let rel = join_rel(prefix, &name);
                if meta.is_dir() {
                    visit(&ent.path(), &rel, depth + 1, out);
                } else if meta.is_file() && is_md(&name) {
                    let mtime = meta
                        .modified()
                        .ok()
                        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                        .map(|d| d.as_millis() as i64)
                        .unwrap_or(0);
                    out.push((rel, mtime, meta.len() as i64));
                }
            }
        }
        let mut out = Vec::new();
        visit(&self.root, "", 0, &mut out);
        out
    }

    pub fn file_exists(&self, rel: &str) -> bool {
        self.resolve(rel).ok().and_then(|p| fs::symlink_metadata(p).ok()).is_some_and(|m| m.is_file() && !is_link(&m))
    }

    pub fn dir_exists(&self, rel: &str) -> bool {
        self.resolve_dir(rel).is_ok()
    }

    /// Resolve a folder; "" is the vault root.
    pub(super) fn resolve_dir(&self, rel: &str) -> Result<PathBuf> {
        if rel.is_empty() {
            return Ok(self.root.clone());
        }
        let p = self.resolve(rel)?;
        match fs::symlink_metadata(&p) {
            Ok(m) if m.is_dir() => Ok(p),
            Ok(_) => Err(AppError::Rejected(format!("{rel}: not a folder"))),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Err(AppError::NotFound(rel.into())),
            Err(e) => Err(e.into()),
        }
    }

    pub fn tree(&self) -> Result<Vec<Entry>> {
        let mut count = 0;
        walk(&self.root, "", 0, &mut count)
    }

    pub fn read_note(&self, rel: &str) -> Result<String> {
        if !is_md(rel) {
            return Err(AppError::Rejected("only .md notes can be opened".into()));
        }
        let p = self.resolve(rel)?;
        let meta = match fs::symlink_metadata(&p) {
            Ok(m) => m,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Err(AppError::NotFound(rel.into())),
            Err(e) => return Err(e.into()),
        };
        if !meta.is_file() {
            return Err(AppError::Rejected(format!("{rel}: not a file")));
        }
        if meta.len() > MAX_NOTE_BYTES {
            return Err(AppError::Rejected(format!("{rel}: larger than {} MB", MAX_NOTE_BYTES >> 20)));
        }
        fs::read_to_string(&p).map_err(|e| match e.kind() {
            io::ErrorKind::InvalidData => AppError::Rejected(format!("{rel}: not valid UTF-8 text")),
            _ => e.into(),
        })
    }

    pub fn write_note(&self, rel: &str, content: &str) -> Result<()> {
        if !is_md(rel) {
            return Err(AppError::Rejected("only .md notes can be written".into()));
        }
        if content.len() as u64 > MAX_NOTE_BYTES {
            return Err(AppError::Rejected("note is too large".into()));
        }
        let p = self.resolve(rel)?;
        if let Ok(m) = fs::symlink_metadata(&p) {
            if !m.is_file() {
                return Err(AppError::Rejected(format!("{rel}: not a file")));
            }
        }
        let parent = p.parent().ok_or_else(|| AppError::InvalidPath(rel.into()))?;
        if !parent.is_dir() {
            return Err(AppError::NotFound(format!("folder for {rel}")));
        }
        atomic_write(&p, content.as_bytes())?;
        Ok(())
    }

    /// Create a new note; returns its vault-relative path.
    pub fn create_note(&self, parent: &str, name: &str) -> Result<String> {
        let name = name.trim();
        let name = if is_md(name) { name.to_string() } else { format!("{name}.md") };
        validate_component(&name)?;
        let dir = self.resolve_dir(parent)?;
        let rel = join_rel(parent, &name);
        let title = &name[..name.len() - 3];
        let mut f = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(dir.join(&name))
            .map_err(|e| match e.kind() {
                io::ErrorKind::AlreadyExists => AppError::Exists(rel.clone()),
                _ => e.into(),
            })?;
        f.write_all(format!("# {title}\n\n").as_bytes())?;
        f.sync_all()?;
        Ok(rel)
    }

    pub fn create_folder(&self, parent: &str, name: &str) -> Result<String> {
        let name = name.trim();
        validate_component(name)?;
        let dir = self.resolve_dir(parent)?;
        let rel = join_rel(parent, name);
        fs::create_dir(dir.join(name)).map_err(|e| match e.kind() {
            io::ErrorKind::AlreadyExists => AppError::Exists(rel.clone()),
            _ => e.into(),
        })?;
        Ok(rel)
    }
}
