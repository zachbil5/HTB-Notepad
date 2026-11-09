//! Vault tests: name rules, traversal and links refused, atomic writes, the tree.

use std::fs;

use crate::error::AppError;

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
    assert!(crate::starter::scaffold_if_empty(&v).unwrap());
    assert!(v.root().join("boxes").is_dir());
    assert!(v.root().join("Welcome.md").is_file());
    assert!(v.root().join("templates/new-box.md").is_file());
    assert!(!crate::starter::scaffold_if_empty(&v).unwrap());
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
    crate::starter::scaffold_if_empty(&v).unwrap();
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
