//! Deleting notes and folders from the tree: which ones may go. Not here:
//! how they go (vault/trash.rs moves them to `.trash/`), or deleting a box
//! from its header (`boxes::delete`, which first checks it is one).

use crate::boxes::BOXES_DIR;
use crate::error::{AppError, Result};
use crate::starter;
use crate::vault::Vault;

/// Move a note or folder to the vault's `.trash/`; returns its new path.
/// The fixed layout (docs/features.md#deleting) and a box's box.md are refused.
pub fn delete(vault: &Vault, rel: &str) -> Result<String> {
    if starter::is_layout(rel) {
        return Err(AppError::Rejected(format!("{rel} is part of the vault layout and can't be deleted")));
    }
    if is_box_notes(rel) {
        return Err(AppError::Rejected("box.md is what makes this folder a box: delete the box instead".into()));
    }
    vault.trash(rel)
}

/// `boxes/<name>/box.md`, compared without case as Windows paths are.
fn is_box_notes(rel: &str) -> bool {
    let parts: Vec<&str> = rel.split('/').collect();
    matches!(parts.as_slice(), [dir, name, file]
        if dir.eq_ignore_ascii_case(BOXES_DIR) && !name.is_empty() && file.eq_ignore_ascii_case("box.md"))
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    fn vault() -> (tempfile::TempDir, Vault) {
        let d = tempfile::tempdir().unwrap();
        let v = Vault::open(d.path()).unwrap();
        (d, v)
    }

    /// paths.ts LAYOUT (which hides Delete in the UI) matches what Rust refuses.
    #[test]
    fn layout_matches_frontend() {
        let ts = include_str!("../../src/lib/core/paths.ts");
        let at = ts.find("export const LAYOUT = [").expect("LAYOUT not in paths.ts");
        let list = &ts[at..at + ts[at..].find(']').unwrap()];
        let mut front: Vec<&str> = list.split('\'').skip(1).step_by(2).collect();
        let mut back: Vec<&str> = starter::layout().collect();
        front.sort_unstable();
        back.sort_unstable();
        assert_eq!(front, back);
    }

    #[test]
    fn deletes_a_stray_note_and_a_plain_folder() {
        let (_d, v) = vault();
        v.create_folder("", BOXES_DIR).unwrap();
        // The bug: an empty note made in boxes/ isn't a box and had no delete.
        v.write_note("boxes/Test.md", "\n").unwrap();
        let moved = delete(&v, "boxes/Test.md").unwrap();
        assert!(moved.starts_with(".trash/Test ") && moved.ends_with(".md"), "{moved}");
        assert!(!v.root().join("boxes/Test.md").exists());
        assert_eq!(fs::read_to_string(v.root().join(&moved)).unwrap(), "\n");

        // A box folder whose box.md is gone is just a folder now.
        v.create_folder(BOXES_DIR, "Old").unwrap();
        v.write_note("boxes/Old/timeline.md", "x").unwrap();
        let moved = delete(&v, "boxes/Old").unwrap();
        assert!(v.root().join(&moved).join("timeline.md").is_file());
        assert!(v.md_files().is_empty(), "nothing in the trash is indexed");
    }

    #[test]
    fn refuses_the_layout_box_md_and_bad_paths() {
        let (_d, v) = vault();
        for d in [BOXES_DIR, "playbooks", "profiles", "techniques", "templates"] {
            v.create_folder("", d).unwrap();
        }
        v.write_note("Welcome.md", "hi").unwrap();
        v.create_folder(BOXES_DIR, "Lame").unwrap();
        v.write_note("boxes/Lame/box.md", "x").unwrap();

        for rel in ["boxes", "BOXES", "playbooks", "profiles", "techniques", "templates", "Welcome.md", "welcome.md"] {
            assert!(matches!(delete(&v, rel), Err(AppError::Rejected(_))), "{rel}");
        }
        assert!(matches!(delete(&v, "boxes/Lame/box.md"), Err(AppError::Rejected(_))));
        assert!(matches!(delete(&v, "Boxes/Lame/BOX.md"), Err(AppError::Rejected(_))));
        for bad in ["", "../x", ".trash", ".index", "a/../b", "boxes/nope.md"] {
            assert!(delete(&v, bad).is_err(), "{bad:?}");
        }
        fs::write(v.root().join("notes.txt"), "x").unwrap();
        assert!(matches!(delete(&v, "notes.txt"), Err(AppError::Rejected(_))), "only notes and folders");
        assert!(v.root().join("boxes/Lame/box.md").is_file() && v.root().join("Welcome.md").is_file());
    }
}
