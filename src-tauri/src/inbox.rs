//! The VM → host shared-folder inbox (docs/security.md#shared-folder-inbox).
//!
//! Everything in the inbox is untrusted: the attack VM may be compromised.
//! - Only plain files directly inside the inbox are considered; links,
//!   junctions, other reparse points, folders and hidden files are ignored.
//! - Names must pass the vault's filename rules (no ':' alternate data
//!   streams, no device names, no traversal) and an extension allowlist.
//! - Files are size-capped and read once into memory, so the content that
//!   is previewed is exactly the content imported (no check/use race).
//! - The app never executes, opens or renders anything from the inbox.

use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::error::{AppError, Result};
use crate::validate::validate_component;
use crate::vault::is_link;

pub const MAX_INBOX_BYTES: u64 = 20 * 1024 * 1024;
const ALLOWED_EXT: &[&str] = &["xml", "nmap", "gnmap", "txt", "log"];
const MAX_LISTED: usize = 200;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InboxFile {
    pub name: String,
    pub size: u64,
    /// Why the file can't be imported, if it can't.
    pub rejected: Option<String>,
}

pub struct Inbox {
    root: PathBuf,
}

fn ext_ok(name: &str) -> bool {
    name.rsplit_once('.').is_some_and(|(_, ext)| ALLOWED_EXT.contains(&ext.to_ascii_lowercase().as_str()))
}

impl Inbox {
    /// Open an inbox folder. It must be a real folder that neither contains
    /// nor sits inside the vault.
    pub fn open(path: &Path, vault_root: Option<&Path>) -> Result<Self> {
        let meta = fs::symlink_metadata(path)?;
        if !meta.is_dir() || is_link(&meta) {
            return Err(AppError::Rejected("the inbox must be a real folder (not a link)".into()));
        }
        let root = fs::canonicalize(path)?;
        if root.parent().is_none() {
            return Err(AppError::Rejected("use a dedicated folder for the inbox, not a drive root".into()));
        }
        if let Some(v) = vault_root {
            if root.starts_with(v) || v.starts_with(&root) {
                return Err(AppError::Rejected("the inbox must be separate from the vault; never share the vault with the VM".into()));
            }
        }
        Ok(Self { root })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn list(&self) -> Result<Vec<InboxFile>> {
        let mut out = Vec::new();
        for ent in fs::read_dir(&self.root)?.flatten().take(MAX_LISTED) {
            let Ok(meta) = ent.metadata() else { continue }; // does not follow links
            let name = match ent.file_name().into_string() {
                Ok(n) => n,
                Err(raw) => {
                    out.push(InboxFile { name: raw.to_string_lossy().into(), size: 0, rejected: Some("name is not valid text".into()) });
                    continue;
                }
            };
            if name.starts_with('.') || meta.is_dir() && !is_link(&meta) {
                continue; // hidden files and plain subfolders are ignored quietly
            }
            let rejected = if is_link(&meta) {
                Some("links and junctions are never followed".to_string())
            } else if let Err(e) = validate_component(&name) {
                Some(e.to_string())
            } else if !ext_ok(&name) {
                Some(format!("only {} files are imported", ALLOWED_EXT.join(", ")))
            } else if meta.len() > MAX_INBOX_BYTES {
                Some(format!("larger than {} MB", MAX_INBOX_BYTES >> 20))
            } else {
                None
            };
            out.push(InboxFile { name, size: meta.len(), rejected });
        }
        out.sort_by_key(|a| a.name.to_lowercase());
        Ok(out)
    }

    fn checked_path(&self, name: &str) -> Result<PathBuf> {
        validate_component(name)?;
        if !ext_ok(name) {
            return Err(AppError::Rejected(format!("{name}: file type not allowed")));
        }
        let path = self.root.join(name);
        let meta = fs::symlink_metadata(&path).map_err(|_| AppError::NotFound(name.into()))?;
        if is_link(&meta) || !meta.is_file() {
            return Err(AppError::Rejected(format!("{name}: not a plain file")));
        }
        if meta.len() > MAX_INBOX_BYTES {
            return Err(AppError::Rejected(format!("{name}: larger than {} MB", MAX_INBOX_BYTES >> 20)));
        }
        Ok(path)
    }

    /// Read a file once, as UTF-8 text, without following reparse points.
    pub fn read(&self, name: &str) -> Result<String> {
        let path = self.checked_path(name)?;
        let file = open_no_follow(&path)?;
        // Re-check on the open handle: it must still be a plain file.
        let meta = file.metadata()?;
        if is_link(&meta) || !meta.is_file() {
            return Err(AppError::Rejected(format!("{name}: changed while opening")));
        }
        let mut buf = Vec::new();
        file.take(MAX_INBOX_BYTES + 1).read_to_end(&mut buf)?;
        if buf.len() as u64 > MAX_INBOX_BYTES {
            return Err(AppError::Rejected(format!("{name}: larger than {} MB", MAX_INBOX_BYTES >> 20)));
        }
        String::from_utf8(buf).map_err(|_| AppError::Rejected(format!("{name}: not UTF-8 text")))
    }

    /// Delete an imported file (still never following links).
    pub fn remove(&self, name: &str) -> Result<()> {
        let path = self.checked_path(name)?;
        fs::remove_file(path)?;
        Ok(())
    }
}

#[cfg(windows)]
fn open_no_follow(path: &Path) -> Result<File> {
    use std::os::windows::fs::OpenOptionsExt;
    // FILE_FLAG_OPEN_REPARSE_POINT: open the link itself, never its target.
    const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
    Ok(fs::OpenOptions::new().read(true).custom_flags(FILE_FLAG_OPEN_REPARSE_POINT).open(path)?)
}

#[cfg(not(windows))]
fn open_no_follow(path: &Path) -> Result<File> {
    use std::os::unix::fs::OpenOptionsExt;
    Ok(fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW).open(path)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_and_reads_safely() {
        let dir = tempfile::tempdir().unwrap();
        let inbox = Inbox::open(dir.path(), None).unwrap();
        fs::write(dir.path().join("scan.xml"), "<nmaprun/>").unwrap();
        fs::write(dir.path().join("evil.exe"), "MZ").unwrap();
        fs::write(dir.path().join(".hidden.txt"), "x").unwrap();
        fs::write(dir.path().join("bin.txt"), [0xff, 0xfe, 0x00]).unwrap();
        fs::create_dir(dir.path().join("sub")).unwrap();

        let files = inbox.list().unwrap();
        let names: Vec<_> = files.iter().map(|f| (f.name.as_str(), f.rejected.is_none())).collect();
        assert_eq!(names, [("bin.txt", true), ("evil.exe", false), ("scan.xml", true)]);

        assert_eq!(inbox.read("scan.xml").unwrap(), "<nmaprun/>");
        assert!(inbox.read("evil.exe").is_err());
        assert!(inbox.read("bin.txt").unwrap_err().to_string().contains("UTF-8"));
        assert!(inbox.read("../scan.xml").is_err());
        assert!(inbox.read("scan.xml:stream").is_err());
        inbox.remove("scan.xml").unwrap();
        assert!(!dir.path().join("scan.xml").exists());
    }

    #[test]
    fn must_be_separate_from_vault() {
        let vault = tempfile::tempdir().unwrap();
        let inner = vault.path().join("inbox");
        fs::create_dir(&inner).unwrap();
        let root = fs::canonicalize(vault.path()).unwrap();
        assert!(Inbox::open(&inner, Some(&root)).is_err());
        assert!(Inbox::open(vault.path(), Some(&root)).is_err());
    }

    #[cfg(windows)]
    #[test]
    fn junction_in_inbox_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        fs::write(outside.path().join("secret.txt"), "secret").unwrap();
        let link = dir.path().join("link.txt");
        let ok = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(&link)
            .arg(outside.path())
            .output()
            .unwrap()
            .status
            .success();
        if !ok {
            return;
        }
        let inbox = Inbox::open(dir.path(), None).unwrap();
        let listed = inbox.list().unwrap();
        assert!(listed.iter().any(|f| f.name == "link.txt" && f.rejected.is_some()));
        assert!(inbox.read("link.txt").is_err());
        assert!(inbox.remove("link.txt").is_err());
        assert!(outside.path().join("secret.txt").exists());
    }
}
