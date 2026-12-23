//! Vault tests: name rules, traversal and links refused, atomic writes, the tree, the trash.

use std::fs;

use crate::error::AppError;

use super::trash::TRASH_DIR;
use super::*;

fn vault() -> (tempfile::TempDir, Vault) {
    let dir = tempfile::tempdir().unwrap();
    let v = Vault::open(dir.path()).unwrap();
    (dir, v)
}

#[test]
fn rejects_bad_components() {
    for bad in [
        "",
        ".",
        "..",
        ".git",
        "a/b",
        "a\\b",
        "C:",
        "con",
        "NUL.md",
        "com1.txt",
        "x ",
        " x",
        "x.",
        "a\u{202E}gpj.md",
        "zero\u{200B}width",
        "tab\tname",
        "q?",
        "*",
        "COM\u{b9}",
        "lpt\u{b3}.md",
        "CONIN$",
        "conout$.md",
    ] {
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
    let status = std::process::Command::new("cmd").args(["/C", "mklink", "/J"]).arg(&link).arg(outside.path()).output().unwrap();
    if !status.status.success() {
        return; // cannot create junction in this environment
    }
    assert!(v.read_note("link/x.md").is_err());
    assert!(v.write_note("link/x.md", "pwn").is_err());
    assert!(v.tree().unwrap().is_empty());
    // Deleting a junction must not move (or touch) what it points to.
    assert!(v.trash_dir("link").is_err());
    assert_eq!(fs::read_to_string(outside.path().join("x.md")).unwrap(), "outside");
}

#[test]
fn trash_moves_a_folder_out_of_sight() {
    let (_d, v) = vault();
    v.create_folder("", "boxes").unwrap();
    v.create_folder("boxes", "Lame").unwrap();
    v.write_note(
        "boxes/Lame/box.md",
        "# Lame
",
    )
    .unwrap();

    let moved = v.trash_dir("boxes/Lame").unwrap();
    assert!(moved.starts_with(".trash/Lame "), "{moved}");
    assert!(!v.root().join("boxes/Lame").exists());
    assert_eq!(
        fs::read_to_string(v.root().join(&moved).join("box.md")).unwrap(),
        "# Lame
"
    );
    // The trash is hidden from the tree and the index, and can't be named.
    assert!(v.md_files().is_empty());
    let top: Vec<String> = v
        .tree()
        .unwrap()
        .into_iter()
        .map(|e| match e {
            Entry::Dir { name, .. } | Entry::File { name, .. } => name,
        })
        .collect();
    assert_eq!(top, ["boxes"]);
    assert!(v.read_note(&format!("{moved}/box.md")).is_err());

    // A second delete of the same name gets its own entry.
    v.create_folder("boxes", "Lame").unwrap();
    let again = v.trash_dir("boxes/Lame").unwrap();
    assert_ne!(again, moved);
    assert!(v.root().join(&again).is_dir() && v.root().join(&moved).is_dir());
}

#[test]
fn trash_refuses_the_root_missing_folders_files_and_a_fake_trash() {
    let (_d, v) = vault();
    assert!(matches!(v.trash_dir(""), Err(AppError::Rejected(_))));
    assert!(matches!(v.trash_dir("nope"), Err(AppError::NotFound(_))));
    for bad in ["../x", ".trash", "a/../b"] {
        assert!(v.trash_dir(bad).is_err(), "{bad:?}");
    }
    v.write_note("note.md", "x").unwrap();
    assert!(v.trash_dir("note.md").is_err(), "files aren't folders");

    v.create_folder("", "keep").unwrap();
    fs::write(v.root().join(TRASH_DIR), "not a folder").unwrap();
    assert!(matches!(v.trash_dir("keep"), Err(AppError::Rejected(_))));
    assert!(v.root().join("keep").is_dir(), "nothing moved");
}

proptest::proptest! {
    /// Whatever name is offered, an accepted one has none of the dangerous
    /// shapes: separators, streams, dot names, trailing dots/spaces, devices.
    #[test]
    fn accepted_names_are_safe(
        // Ordinary words mixed with every dangerous piece, so most cases are
        // one bad fragment away from a valid name.
        pieces in proptest::collection::vec(
            "(notes|Lame|x\\.md|a-b_c|CON|nul|com1|lpt¹|\\.|\\.\\.| |:|/|\\\\|<|>|\\||\\?|\\*|\u{0}|\u{1f}|\u{200b}|\u{202e})",
            1..5,
        )
    ) {
        let name = pieces.concat();
        if validate_component(&name).is_ok() {
            proptest::prop_assert!(!name.is_empty());
            proptest::prop_assert!(!name.contains(['/', '\\', ':', '<', '>', '|', '?', '*']));
            proptest::prop_assert!(!name.starts_with('.') && !name.ends_with('.') && !name.ends_with(' '));
            let hidden = name.chars().any(|c| c.is_control() || c == '\u{200b}' || c == '\u{202e}');
            proptest::prop_assert!(!hidden, "{:?}", name);
        }
    }

    /// Resolving any relative path either fails or stays inside the vault.
    #[test]
    fn resolved_paths_stay_inside_the_vault(parts in proptest::collection::vec("(\\.\\.|\\.|[a-z]{1,6}|[A-Z]:|\\\\|)", 1..6)) {
        let (_d, v) = vault();
        let rel = parts.join("/");
        if let Ok(p) = v.resolve(&rel) {
            proptest::prop_assert!(p.starts_with(v.root()), "{rel:?} -> {p:?}");
            let inside = p.strip_prefix(v.root()).unwrap();
            proptest::prop_assert!(inside.components().all(|c| matches!(c, std::path::Component::Normal(_))), "{rel:?} -> {p:?}");
        }
    }
}
