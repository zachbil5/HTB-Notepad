//! Findings tests: which techniques become findings for a box, the report
//! order and markdown, and writing a mapping into a technique note.

use std::collections::BTreeMap;

use super::*;
use crate::boxes::{Difficulty, NewBox, Os, Profile};

fn setup() -> (tempfile::TempDir, Vault) {
    let dir = tempfile::tempdir().unwrap();
    let v = Vault::open(dir.path()).unwrap();
    v.create_folder("", "techniques").unwrap();
    for n in ["Lame", "Blue"] {
        let input = NewBox {
            name: n.into(),
            ip: String::new(),
            domain: String::new(),
            hosts: vec![],
            os: Os::Linux,
            difficulty: Difficulty::Easy,
            profile: Profile::Parrot,
            vars: Default::default(),
        };
        boxes::create(&v, input).unwrap();
    }
    v.create_file("techniques/Password reuse.md", "---\nfinding: Password reuse across services\ncontrol: IA-5 Authenticator Management\nseverity: high\n---\n# Password reuse\n").unwrap();
    v.create_file("techniques/SUID abuse.md", "---\nfinding: Unnecessary SUID binary trusting $PATH\nseverity: critical\n---\n# SUID abuse\n").unwrap();
    v.create_file("techniques/Anon FTP.md", "---\nfinding: Anonymous FTP with readable files\nseverity: banana\n---\n# Anon FTP\n").unwrap();
    v.create_file("techniques/Kerberoasting.md", "# Kerberoasting\n\n## What it is\n").unwrap();
    (dir, v)
}

fn usage(path: &str, title: &str, boxes: &[&str]) -> TechniqueUsage {
    TechniqueUsage { path: path.into(), title: title.into(), boxes: boxes.iter().map(|b| b.to_string()).collect() }
}

fn link(path: &str, box_name: &str, line: &str) -> Backlink {
    Backlink { path: path.into(), title: path.rsplit('/').next().unwrap().trim_end_matches(".md").into(), box_name: Some(box_name.into()), line: line.into() }
}

fn index() -> (Vec<TechniqueUsage>, BTreeMap<String, Vec<Backlink>>) {
    let t = vec![
        usage("techniques/Password reuse.md", "Password reuse", &["Lame", "Blue"]),
        usage("techniques/SUID abuse.md", "SUID abuse", &["Lame"]),
        usage("techniques/Anon FTP.md", "Anon FTP", &["Lame"]),
        usage("techniques/Kerberoasting.md", "Kerberoasting", &["Lame"]),
        usage("techniques/Unused.md", "Unused", &[]),
    ];
    let mut links = BTreeMap::new();
    links.insert(
        "techniques/Password reuse.md".to_string(),
        vec![link("boxes/Lame/box.md", "Lame", "[[Password reuse]] with admin:Summer2024"), link("boxes/Blue/box.md", "Blue", "[[Password reuse]]")],
    );
    links.insert("techniques/SUID abuse.md".to_string(), vec![link("boxes/Lame/services/22-ssh.md", "Lame", "[[SUID abuse]]")]);
    (t, links)
}

#[test]
fn a_box_lists_its_techniques_findings_most_severe_first() {
    let (_d, v) = setup();
    let (t, links) = index();
    let f = box_findings(&v, "Lame", &t, &links).unwrap();
    let rows: Vec<_> = f.findings.iter().map(|x| (x.title.as_str(), x.severity, x.control.as_str())).collect();
    assert_eq!(
        rows,
        [
            ("Unnecessary SUID binary trusting $PATH", Some(Severity::Critical), ""),
            ("Password reuse across services", Some(Severity::High), "IA-5 Authenticator Management"),
            ("Anonymous FTP with readable files", None, ""),
        ],
        "an unknown severity is unrated, and unrated goes last"
    );
    // Evidence is only this box's notes.
    assert_eq!(f.findings[1].evidence.iter().map(|e| e.path.as_str()).collect::<Vec<_>>(), ["boxes/Lame/box.md"]);
    assert_eq!(f.unmapped.iter().map(|u| u.title.as_str()).collect::<Vec<_>>(), ["Kerberoasting"]);

    let blue = box_findings(&v, "Blue", &t, &links).unwrap();
    assert_eq!(blue.findings.len(), 1);
    assert!(blue.unmapped.is_empty());
    assert!(box_findings(&v, "Nope", &t, &links).is_err());
}

#[test]
fn the_markdown_report_names_notes_but_never_quotes_them() {
    let (_d, v) = setup();
    let (t, links) = index();
    let md = box_findings(&v, "Lame", &t, &links).unwrap().markdown;
    assert!(md.starts_with("# Lame · Findings\n\n1. **Unnecessary SUID binary trusting $PATH** (Critical)\n"), "{md}");
    assert!(md.contains("2. **Password reuse across services** (High)\n   - Control: IA-5 Authenticator Management\n   - Technique: Password reuse\n   - Seen in: box\n"), "{md}");
    assert!(md.contains("(Unrated)"));
    assert!(!md.contains("Summer2024"), "a linking line can hold loot; the report doesn't quote lines");
    let none = box_findings(&v, "Blue", &[], &BTreeMap::new()).unwrap().markdown;
    assert_eq!(none, "# Blue · Findings\n\nNo findings mapped yet.\n");
}

#[test]
fn mapping_a_technique_writes_only_its_three_fields() {
    let (_d, v) = setup();
    let p = "techniques/Kerberoasting.md";
    set_mapping(&v, p, "  Service account with a\ncrackable password ", "IA-5", Some(Severity::High)).unwrap();
    let doc = v.read_note(p).unwrap();
    assert_eq!(doc, "---\nfinding: \"Service account with a crackable password\"\ncontrol: IA-5\nseverity: high\n---\n# Kerberoasting\n\n## What it is\n");
    let (t, links) = index();
    assert!(box_findings(&v, "Lame", &t, &links).unwrap().unmapped.is_empty());

    // Existing fields keep their place; clearing the finding clears the rest.
    let p = "techniques/Password reuse.md";
    set_mapping(&v, p, "", "kept?", Some(Severity::Low)).unwrap();
    assert!(v.read_note(p).unwrap().starts_with("---\nfinding:\ncontrol:\nseverity:\n---\n# Password reuse\n"));

    for bad in ["boxes/Lame/box.md", "techniques/sub/x.md", "techniques/../boxes/Lame/box.md", "Welcome.md"] {
        assert!(set_mapping(&v, bad, "x", "", None).is_err(), "{bad}");
    }
}
