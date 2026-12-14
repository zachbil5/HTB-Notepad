//! Adding evidence on a temporary vault.

use std::collections::BTreeMap;

use super::*;
use crate::boxes::{self, Difficulty, NewBox, Os, Profile};
use crate::services;
use crate::vault::Vault;

const AXFR: &str = "; <<>> DiG 9.18 <<>> axfr @10.10.11.5 cozy.htb\n\
cozy.htb. 604800 IN SOA ns1.cozy.htb. root.cozy.htb. 2 604800 86400 2419200 604800\n\
dev.cozy.htb. 604800 IN A 10.10.11.5\n\
www.cozy.htb. 604800 IN A 10.10.11.5\n";

fn setup(domain: &str) -> (tempfile::TempDir, Vault) {
    let dir = tempfile::tempdir().unwrap();
    let v = Vault::open(dir.path()).unwrap();
    let new = NewBox {
        name: "Cozy".into(),
        ip: "10.10.11.5".into(),
        domain: domain.into(),
        hosts: vec![],
        os: Os::Linux,
        difficulty: Difficulty::Easy,
        profile: Profile::Parrot,
        vars: BTreeMap::new(),
    };
    boxes::create(&v, new).unwrap();
    (dir, v)
}

fn input(tool: &str) -> EvidenceInput {
    EvidenceInput { tool: tool.into(), target: None, domain: None, hosts: vec![] }
}

#[test]
fn preview_shows_the_head_and_suggestions() {
    let (_d, v) = setup("");
    let p = preview(&v, "Cozy", &format!("{AXFR}\u{1b}[31mred\u{1b}[0m\n")).unwrap();
    assert_eq!(p.lines, 5);
    assert_eq!(p.tool_hint.as_deref(), Some("dig"));
    assert!(p.head.ends_with("\nred"), "escape codes are cleaned: {:?}", p.head);
    assert_eq!(p.suggestions.domain.as_deref(), Some("cozy.htb"));
    assert_eq!(p.suggestions.hosts, ["ns1.cozy.htb", "dev.cozy.htb", "www.cozy.htb"]);
    assert!(preview(&v, "Cozy", " \n\u{1b}[0m\n").is_err(), "empty after cleaning");
}

#[test]
fn adds_a_note_a_link_and_a_timeline_entry() {
    let (_d, v) = setup("cozy.htb");
    let out = "/admin (Status: 301)\n````\n## not a heading\n[[not a link]]\n";
    let r = add(&v, "Cozy", out, Source::Inbox("gob]]`x`.txt"), &input("Gobuster")).unwrap();
    assert!(r.note.starts_with("boxes/Cozy/scans/") && r.note.ends_with("-gobuster.md"), "{}", r.note);
    assert_eq!(r.target, "boxes/Cozy/box.md");
    assert_eq!((r.hosts_added, r.domain_set), (0, false));

    let note = v.read_note(&r.note).unwrap();
    assert!(note.starts_with("# gobuster · "));
    assert!(note.contains("Source: inbox file `` gob]]`x`.txt ``"), "{note}");
    assert!(note.contains("`````\n/admin (Status: 301)\n````\n## not a heading"), "{note}");

    let link = format!("[[{}]]", r.note.trim_end_matches(".md"));
    let box_md = v.read_note("boxes/Cozy/box.md").unwrap();
    assert!(box_md.contains("## Evidence\n\n- ") && box_md.contains(&link), "{box_md}");
    assert!(boxes::get(&v, "Cozy").is_ok(), "box.md still parses");

    let timeline = v.read_note("boxes/Cozy/timeline.md").unwrap();
    assert!(timeline.contains("· evidence\n\nAdded gobuster output (4 lines, inbox file"), "{timeline}");
    assert!(timeline.contains(&link));
}

#[test]
fn files_against_a_service_note_only() {
    let (_d, v) = setup("");
    let svc = services::add(&v, "Cozy", 445, "tcp", "microsoft-ds").unwrap();
    let mut i = input("enum4linux");
    i.target = Some(svc.path.clone());
    let r = add(&v, "Cozy", "Domain Name: COZY\n", Source::Pasted, &i).unwrap();
    assert_eq!(r.target, svc.path);
    assert!(v.read_note(&svc.path).unwrap().contains("## Evidence\n\n- "));

    for bad in ["boxes/Cozy/timeline.md", "boxes/Other/box.md", "../x.md"] {
        i.target = Some(bad.into());
        assert!(add(&v, "Cozy", "x", Source::Pasted, &i).is_err(), "{bad}");
    }
    assert!(add(&v, "Cozy", "x", Source::Pasted, &input("a/b")).is_err(), "tool must be a safe name");
}

#[test]
fn ticked_hosts_must_have_been_offered() {
    let (_d, v) = setup("");
    let mut i = input("dig");
    i.domain = Some("cozy.htb".into());
    i.hosts = vec!["dev.cozy.htb".into(), "WWW.cozy.htb.".into()];
    let r = add(&v, "Cozy", AXFR, Source::Pasted, &i).unwrap();
    assert_eq!((r.hosts_added, r.domain_set), (2, true));
    let meta = boxes::get(&v, "Cozy").unwrap().meta;
    assert_eq!(meta.domain.as_deref(), Some("cozy.htb"));
    assert_eq!(meta.hosts, ["dev.cozy.htb", "www.cozy.htb"]);
    assert!(v.read_note("boxes/Cozy/box.md").unwrap().contains("## Evidence"), "link survives the box patch");

    // Not in the output, already added, or a different domain: refused, and nothing is written.
    let scans_before = v.list_md("boxes/Cozy/scans").len();
    for (domain, host) in [(None, "evil.htb"), (None, "a.htb;id"), (Some("other.htb"), "ns1.cozy.htb")] {
        let i = EvidenceInput { tool: "dig".into(), target: None, domain: domain.map(Into::into), hosts: vec![host.into()] };
        assert!(add(&v, "Cozy", AXFR, Source::Pasted, &i).is_err(), "{host}");
    }
    assert_eq!(v.list_md("boxes/Cozy/scans").len(), scans_before);
}
