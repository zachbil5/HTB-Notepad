//! Index tests: links outside code, search, backlinks, technique usage,
//! incremental sync, and loot kept out of search.

use crate::vault::Vault;

use super::links::extract_links;
use super::*;

fn setup() -> (tempfile::TempDir, Vault, Index) {
    let dir = tempfile::tempdir().unwrap();
    let v = Vault::open(dir.path()).unwrap();
    v.create_folder("", "techniques").unwrap();
    v.create_folder("", "boxes").unwrap();
    v.create_folder("boxes", "Lame").unwrap();
    v.create_file("techniques/SUID abuse.md", "# SUID abuse\n\nFind binaries with the setuid bit.\n").unwrap();
    v.create_file(
        "boxes/Lame/box.md",
        "---\nip: 10.10.10.3\n---\n# Lame\n\nUsed [[SUID abuse]] and [[techniques/SUID abuse|again]].\n```\n[[not a link]]\n```\nSamba was old.\n",
    )
    .unwrap();
    let mut idx = Index::open(&v).unwrap();
    idx.sync(&v).unwrap();
    (dir, v, idx)
}

#[test]
fn links_are_extracted_outside_code() {
    let links = extract_links("a [[One]] b [[two#h|alias]] [[One]]\n```\n[[x]]\n```\n[[ Dir\\Three.md ]]");
    let targets: Vec<_> = links.iter().map(|(t, _)| t.as_str()).collect();
    assert_eq!(targets, ["one", "two", "dir/three"]);

    // Pasted output is stored in a longer fence that may hold ``` lines;
    // links inside it are still code (regression: the old toggle closed early).
    let pasted = crate::markdown::fenced(
        "",
        "```
[[inside]]
```",
    );
    let links = extract_links(&format!(
        "{pasted}
[[after]]"
    ));
    let targets: Vec<_> = links.iter().map(|(t, _)| t.as_str()).collect();
    assert_eq!(targets, ["after"]);
}

#[test]
fn search_finds_and_highlights() {
    let (_d, _v, idx) = setup();
    let hits = idx.search("samba", 10).unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].path, "boxes/Lame/box.md");
    assert_eq!(hits[0].box_name.as_deref(), Some("Lame"));
    assert!(hits[0].snippet.contains("\u{2}Samba\u{3}"), "{}", hits[0].snippet);
    // IPs and prefixes work; FTS syntax in user input is neutralised.
    assert_eq!(idx.search("10.10.10.3", 10).unwrap().len(), 1);
    assert_eq!(idx.search("setu", 10).unwrap().len(), 1);
    for q in ["\"", "NEAR(", "a OR", "*", "title:x", "-", "); DROP TABLE notes; --"] {
        assert!(idx.search(q, 10).is_ok(), "{q:?} should not error");
    }
}

#[test]
fn backlinks_and_resolve() {
    let (_d, _v, idx) = setup();
    let bl = idx.backlinks("techniques/SUID abuse.md").unwrap();
    assert_eq!(bl.len(), 1, "both link forms from one note count once");
    assert_eq!(bl[0].path, "boxes/Lame/box.md");
    assert!(bl[0].line.contains("[[SUID abuse]]"));
    assert_eq!(idx.resolve("suid ABUSE").unwrap().as_deref(), Some("techniques/SUID abuse.md"));
    assert_eq!(idx.resolve("techniques/SUID abuse").unwrap().as_deref(), Some("techniques/SUID abuse.md"));
    assert_eq!(idx.resolve("not a link").unwrap(), None);
}

#[test]
fn technique_usage_counts_boxes() {
    let (_d, v, mut idx) = setup();
    v.create_file("techniques/Kerberoasting.md", "# Kerberoasting\n").unwrap();
    v.create_folder("boxes", "Active").unwrap();
    v.create_file("boxes/Active/box.md", "# Active\n\n[[SUID abuse]] was not needed; [[Kerberoasting]] was.\n").unwrap();
    v.create_file("boxes/Active/timeline.md", "# t\n\n[[Kerberoasting]]\n").unwrap();
    v.create_file("Welcome.md", "# Welcome\n\n[[SUID abuse]]\n").unwrap();
    idx.sync(&v).unwrap();
    let usage = idx.technique_usage().unwrap();
    let summary: Vec<(&str, Vec<&str>)> = usage.iter().map(|t| (t.title.as_str(), t.boxes.iter().map(String::as_str).collect())).collect();
    assert_eq!(summary, [("SUID abuse", vec!["Active", "Lame"]), ("Kerberoasting", vec!["Active"])]);
}

#[test]
fn loot_is_not_searchable() {
    let (_d, v, mut idx) = setup();
    v.create_file(
        "boxes/Lame/loot.md",
        "# Lame · Loot

| smb | makis | Hunter2Secret | share |

See [[SUID abuse]].
",
    )
    .unwrap();
    idx.sync(&v).unwrap();
    assert!(idx.search("Hunter2Secret", 10).unwrap().is_empty());
    assert!(idx.search("makis", 10).unwrap().is_empty());
    let titles: Vec<_> = idx.search("loot", 10).unwrap().into_iter().map(|h| (h.path, h.snippet)).collect();
    assert!(titles.iter().all(|(_, snip)| !snip.contains("Hunter2")), "{titles:?}");
    assert!(idx.backlinks("techniques/SUID abuse.md").unwrap().iter().all(|b| !b.path.ends_with("loot.md")));
}

#[test]
fn incremental_sync() {
    let (_d, v, mut idx) = setup();
    assert_eq!(idx.sync(&v).unwrap(), 0, "nothing changed");
    v.write_note("techniques/SUID abuse.md", "# SUID abuse\n\nNow mentions capabilities too.\n").unwrap();
    v.create_file("techniques/Kerberoasting.md", "# Kerberoasting\n").unwrap();
    assert_eq!(idx.sync(&v).unwrap(), 2);
    assert_eq!(idx.search("capabilities", 5).unwrap().len(), 1);
    std::fs::remove_file(v.root().join("techniques/Kerberoasting.md")).unwrap();
    idx.sync(&v).unwrap();
    assert!(idx.search("kerberoasting", 5).unwrap().is_empty());
    assert!(v.tree().unwrap().iter().all(|e| !matches!(e, crate::vault::Entry::Dir { name, .. } if name == ".index")));
}

proptest::proptest! {
    /// Any note text yields links without crashing, and link targets are
    /// always normalized (no `|`, `#`, backslashes or a leading `/`).
    #[test]
    fn links_never_panic_and_are_normalized(text in "([^\n]{0,30}|\\[\\[[^\n\\]]{0,20}\\]\\]|```[a-z]{0,3})(\n([^\n]{0,30}|\\[\\[[^\n\\]]{0,20}\\]\\]|```[a-z]{0,3})){0,10}") {
        for (target, _) in extract_links(&text) {
            proptest::prop_assert!(!target.contains(['|', '#', '\\']) && !target.starts_with('/'), "{target:?}");
        }
    }
}
