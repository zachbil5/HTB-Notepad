//! Content the app ships and writes into vaults: the first-run layout, the
//! starter playbooks, profiles and templates, and the built-in templates
//! used when a vault has none of its own. Nothing here reads notes back.

use std::fs;

use crate::boxes::BOXES_DIR;
use crate::error::{AppError, Result};
use crate::vault::{atomic_write, Vault, TECHNIQUES_DIR};

/// Built-in body for a new box's notes (`templates/new-box.md` overrides it).
pub const NEW_BOX: &str = include_str!("../resources/new-box.md");
/// Built-in retrospective (`templates/retrospective.md` overrides it).
pub const RETROSPECTIVE: &str = include_str!("../resources/retrospective.md");
/// Every box's loot.md starts from this.
pub const LOOT: &str = include_str!("../resources/loot.md");

const WELCOME: &str = include_str!("../resources/Welcome.md");
const WELCOME_NOTE: &str = "Welcome.md";
const GITIGNORE: &str = "# HTB Notepad\n.index/\n**/loot.md\n*.tmp\n";
const FOLDERS: &[&str] = &[BOXES_DIR, TECHNIQUES_DIR, "playbooks", "profiles", "templates"];

/// Starter playbooks, profiles and templates: added where a file doesn't exist yet
/// (on first run, and by "Add missing starter files").
const SEEDS: &[(&str, &str)] = &[
    ("playbooks/recon.md", include_str!("../resources/playbooks/recon.md")),
    ("playbooks/enumeration.md", include_str!("../resources/playbooks/enumeration.md")),
    ("playbooks/web.md", include_str!("../resources/playbooks/web.md")),
    ("playbooks/smb.md", include_str!("../resources/playbooks/smb.md")),
    ("playbooks/ftp.md", include_str!("../resources/playbooks/ftp.md")),
    ("playbooks/ssh.md", include_str!("../resources/playbooks/ssh.md")),
    ("playbooks/dns.md", include_str!("../resources/playbooks/dns.md")),
    ("playbooks/snmp.md", include_str!("../resources/playbooks/snmp.md")),
    ("playbooks/active-directory.md", include_str!("../resources/playbooks/active-directory.md")),
    ("playbooks/databases.md", include_str!("../resources/playbooks/databases.md")),
    ("playbooks/remote-access.md", include_str!("../resources/playbooks/remote-access.md")),
    ("playbooks/foothold.md", include_str!("../resources/playbooks/foothold.md")),
    ("playbooks/linux-privesc.md", include_str!("../resources/playbooks/linux-privesc.md")),
    ("playbooks/windows-privesc.md", include_str!("../resources/playbooks/windows-privesc.md")),
    ("playbooks/retrospective.md", include_str!("../resources/playbooks/retrospective.md")),
    ("profiles/parrot.md", include_str!("../resources/profiles/parrot.md")),
    ("profiles/kali.md", include_str!("../resources/profiles/kali.md")),
    ("templates/technique.md", include_str!("../resources/templates/technique.md")),
];

/// The vault's fixed layout: the top-level folders and Welcome.md that the
/// app creates. Compared without case, as Windows paths are.
pub fn is_layout(rel: &str) -> bool {
    FOLDERS.iter().chain([&WELCOME_NOTE]).any(|f| f.eq_ignore_ascii_case(rel))
}

/// The fixed layout's paths, for the frontend contract test.
#[cfg(test)]
pub fn layout() -> impl Iterator<Item = &'static str> {
    FOLDERS.iter().copied().chain([WELCOME_NOTE])
}

/// Write the starter files that don't exist yet; returns how many were added.
pub fn seed(vault: &Vault) -> Result<usize> {
    let mut written = 0;
    for (path, content) in SEEDS {
        let dir = path.split('/').next().unwrap_or_default();
        if !vault.dir_exists(dir) {
            vault.create_folder("", dir)?;
        }
        match vault.create_file(path, content) {
            Ok(()) => written += 1,
            Err(AppError::Exists(_)) => {}
            Err(e) => return Err(e),
        }
    }
    Ok(written)
}

/// The starter playbooks as (vault path, content), for merging their hints
/// into playbooks a vault already has.
pub fn playbooks() -> impl Iterator<Item = (&'static str, &'static str)> {
    SEEDS.iter().copied().filter(|(p, _)| p.starts_with("playbooks/"))
}

/// Vault paths of the starter files.
#[cfg(test)]
pub fn seed_paths() -> impl Iterator<Item = &'static str> {
    SEEDS.iter().map(|(p, _)| *p)
}

/// Create the standard layout, but only in an empty folder so we never
/// litter an existing directory. Returns whether anything was created.
pub fn scaffold_if_empty(vault: &Vault) -> Result<bool> {
    let root = vault.root();
    if fs::read_dir(root)?.next().is_some() {
        return Ok(false);
    }
    for d in FOLDERS {
        fs::create_dir(root.join(d))?;
    }
    atomic_write(&root.join(".gitignore"), GITIGNORE.as_bytes())?;
    atomic_write(&root.join(WELCOME_NOTE), WELCOME.as_bytes())?;
    atomic_write(&root.join("templates").join("new-box.md"), NEW_BOX.as_bytes())?;
    atomic_write(&root.join("templates").join("retrospective.md"), RETROSPECTIVE.as_bytes())?;
    seed(vault)?;
    Ok(true)
}

/// Replace Welcome.md with the latest built-in version (docs/features.md#getting-started).
/// The old page goes to `.trash/` first, so nothing you wrote there is lost.
/// Returns false when it was already the latest, and changes nothing then.
pub fn refresh_welcome(vault: &Vault) -> Result<bool> {
    match vault.read_note(WELCOME_NOTE) {
        Ok(doc) if doc == WELCOME => return Ok(false),
        Ok(_) => {
            vault.trash(WELCOME_NOTE)?;
        }
        Err(AppError::NotFound(_)) => {}
        Err(e) => return Err(e),
    }
    vault.create_file(WELCOME_NOTE, WELCOME)?;
    Ok(true)
}

#[cfg(test)]
mod welcome_tests {
    use super::*;

    #[test]
    fn refreshing_welcome_keeps_the_old_page_in_trash() {
        let dir = tempfile::tempdir().unwrap();
        let v = Vault::open(dir.path()).unwrap();
        assert!(refresh_welcome(&v).unwrap(), "created when missing");
        assert!(!refresh_welcome(&v).unwrap(), "already the latest: nothing changes");

        v.write_note(WELCOME_NOTE, "# Welcome\n\nMy own notes here.\n").unwrap();
        assert!(refresh_welcome(&v).unwrap());
        assert_eq!(v.read_note(WELCOME_NOTE).unwrap(), WELCOME);
        let trashed: Vec<_> = std::fs::read_dir(dir.path().join(".trash")).unwrap().flatten().collect();
        assert_eq!(trashed.len(), 1);
        assert_eq!(std::fs::read_to_string(trashed[0].path()).unwrap(), "# Welcome\n\nMy own notes here.\n");
    }
}
