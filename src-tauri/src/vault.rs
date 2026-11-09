//! Vault filesystem access. All paths from the frontend are vault-relative,
//! '/'-separated strings that are validated component by component and never
//! allowed to traverse links (DESIGN §6.4: the webview gets no raw fs access).

use std::fs::{self, Metadata, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::Serialize;

use crate::error::{AppError, Result};

pub const MAX_NOTE_BYTES: u64 = 10 * 1024 * 1024;
const MAX_REL_PATH: usize = 1024;
const MAX_DEPTH: usize = 24;
const MAX_ENTRIES: usize = 20_000;

/// Technique notes; wikilinks to missing notes are created here.
pub const TECHNIQUES_DIR: &str = "techniques";
const SCAFFOLD_DIRS: &[&str] = &[crate::boxes::BOXES_DIR, TECHNIQUES_DIR, "playbooks", "profiles", "templates"];
const GITIGNORE: &str = "# HTB Notepad\n.index/\n**/loot.md\n*.tmp\n";
const WELCOME: &str = include_str!("../resources/Welcome.md");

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
    File { name: String, path: String },
}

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

fn is_md(name: &str) -> bool {
    name.to_ascii_lowercase().ends_with(".md")
}

/// Bidi overrides and zero-width characters can disguise a name (DESIGN §6.5).
pub fn is_deceptive(ch: char) -> bool {
    matches!(ch, '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{FEFF}')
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

fn split_rel(rel: &str) -> Result<Vec<&str>> {
    if rel.len() > MAX_REL_PATH {
        return Err(AppError::InvalidPath("path too long".into()));
    }
    rel.split('/').map(|c| validate_component(c).map(|_| c)).collect()
}

/// Write via temp file + fsync + rename so a crash never leaves a half-written note.
pub fn atomic_write(target: &Path, data: &[u8]) -> io::Result<()> {
    let dir = target
        .parent()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "target has no parent"))?;
    let name = target.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let tmp = dir.join(format!(".{name}.{}.{nanos}.tmp", std::process::id()));

    let result = (|| {
        let mut f = OpenOptions::new().write(true).create_new(true).open(&tmp)?;
        f.write_all(data)?;
        f.sync_all()?;
        drop(f);
        rename_with_retry(&tmp, target)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

/// On Windows, antivirus or indexers can briefly hold the target open.
fn rename_with_retry(from: &Path, to: &Path) -> io::Result<()> {
    let mut attempt = 0;
    loop {
        match fs::rename(from, to) {
            Err(e) if e.kind() == io::ErrorKind::PermissionDenied && attempt < 5 => {
                attempt += 1;
                std::thread::sleep(Duration::from_millis(25 * attempt));
            }
            other => return other,
        }
    }
}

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
                (meta.is_file() && !is_link(&meta) && is_md(&name)).then(|| Self::join_rel(rel_dir, &name))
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
                let rel = Vault::join_rel(prefix, &name);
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
    fn resolve_dir(&self, rel: &str) -> Result<PathBuf> {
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

    fn join_rel(parent: &str, name: &str) -> String {
        if parent.is_empty() { name.to_string() } else { format!("{parent}/{name}") }
    }

    /// Create the standard layout, but only in an empty folder so we never
    /// litter an existing directory.
    pub fn scaffold_if_empty(&self) -> Result<bool> {
        if fs::read_dir(&self.root)?.next().is_some() {
            return Ok(false);
        }
        for d in SCAFFOLD_DIRS {
            fs::create_dir(self.root.join(d))?;
        }
        atomic_write(&self.root.join(".gitignore"), GITIGNORE.as_bytes())?;
        atomic_write(&self.root.join("Welcome.md"), WELCOME.as_bytes())?;
        atomic_write(&self.root.join("templates").join("new-box.md"), crate::boxes::DEFAULT_TEMPLATE.as_bytes())?;
        atomic_write(&self.root.join("templates").join("retrospective.md"), crate::boxes::RETRO_TEMPLATE.as_bytes())?;
        crate::playbook::seed(self)?;
        Ok(true)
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
        let rel = Self::join_rel(parent, &name);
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
        let rel = Self::join_rel(parent, name);
        fs::create_dir(dir.join(name)).map_err(|e| match e.kind() {
            io::ErrorKind::AlreadyExists => AppError::Exists(rel.clone()),
            _ => e.into(),
        })?;
        Ok(rel)
    }
}

fn walk(dir: &Path, prefix: &str, depth: usize, count: &mut usize) -> Result<Vec<Entry>> {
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
        let path = Vault::join_rel(prefix, &name);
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

#[cfg(test)]
mod tests {
    use super::*;

    fn vault() -> (tempfile::TempDir, Vault) {
        let dir = tempfile::tempdir().unwrap();
        let v = Vault::open(dir.path()).unwrap();
        (dir, v)
    }

    #[test]
    fn rejects_bad_components() {
        for bad in ["", ".", "..", ".git", "a/b", "a\\b", "C:", "con", "NUL.md", "com1.txt", "x ", " x", "x.",
            "a\u{202E}gpj.md", "zero\u{200B}width", "tab\tname", "q?", "*", "COM\u{b9}", "lpt\u{b3}.md", "CONIN$", "conout$.md"]
        {
            assert!(validate_component(bad).is_err(), "{bad:?} should be rejected");
        }
        for ok in ["Lame", "Welcome.md", "80-http.md", "SUID abuse.md", "connection.md", "com10"] {
            assert!(validate_component(ok).is_ok(), "{ok:?} should be accepted");
        }
    }

    #[test]
    fn rejects_traversal_and_absolute_paths() {
        let (_d, v) = vault();
        for bad in ["../x.md", "a/../../x.md", "/etc/passwd", "C:/Windows/win.ini", "\\\\server\\share", "a//b.md", ""] {
            assert!(v.resolve(bad).is_err(), "{bad:?} should be rejected");
        }
    }

    #[test]
    fn scaffold_only_when_empty() {
        let (_d, v) = vault();
        assert!(v.scaffold_if_empty().unwrap());
        assert!(v.root().join("boxes").is_dir());
        assert!(v.root().join("Welcome.md").is_file());
        assert!(v.root().join("templates/new-box.md").is_file());
        assert!(!v.scaffold_if_empty().unwrap());
    }

    #[test]
    fn create_write_read_roundtrip() {
        let (_d, v) = vault();
        let folder = v.create_folder("", "boxes").unwrap();
        let rel = v.create_note(&folder, "Lame").unwrap();
        assert_eq!(rel, "boxes/Lame.md");
        assert!(matches!(v.create_note(&folder, "Lame"), Err(AppError::Exists(_))));
        v.write_note(&rel, "# Lame\n\n10.10.10.3\n").unwrap();
        assert_eq!(v.read_note(&rel).unwrap(), "# Lame\n\n10.10.10.3\n");
        // no temp files left behind
        let leftovers: Vec<_> = fs::read_dir(v.root().join("boxes")).unwrap().collect();
        assert_eq!(leftovers.len(), 1);
    }

    #[test]
    fn only_markdown_is_readable() {
        let (_d, v) = vault();
        fs::write(v.root().join("secret.txt"), "x").unwrap();
        assert!(v.read_note("secret.txt").is_err());
        assert!(v.write_note("evil.exe", "x").is_err());
    }

    #[test]
    fn tree_hides_dotfiles_and_non_markdown() {
        let (_d, v) = vault();
        v.scaffold_if_empty().unwrap();
        fs::write(v.root().join("notes.txt"), "x").unwrap();
        let tree = v.tree().unwrap();
        let names: Vec<_> = tree
            .iter()
            .map(|e| match e {
                Entry::Dir { name, .. } | Entry::File { name, .. } => name.as_str(),
            })
            .collect();
        assert_eq!(names, ["boxes", "playbooks", "profiles", "techniques", "templates", "Welcome.md"]);
    }

    #[cfg(windows)]
    #[test]
    fn junctions_are_not_followed() {
        let (_d, v) = vault();
        let outside = tempfile::tempdir().unwrap();
        fs::write(outside.path().join("x.md"), "outside").unwrap();
        let link = v.root().join("link");
        let status = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(&link)
            .arg(outside.path())
            .output()
            .unwrap();
        if !status.status.success() {
            return; // cannot create junction in this environment
        }
        assert!(v.read_note("link/x.md").is_err());
        assert!(v.write_note("link/x.md", "pwn").is_err());
        assert!(v.tree().unwrap().is_empty());
        assert_eq!(fs::read_to_string(outside.path().join("x.md")).unwrap(), "outside");
    }
}
