//! Loot tests: the template round-trips, hand-written text is kept, and
//! saving cleans values and ticks owned milestones.

use crate::boxes::{self, Difficulty, NewBox, Os, Profile};
use crate::vault::Vault;

use super::doc::{parse, render};
use super::*;
use std::collections::BTreeMap;

const TEMPLATE: &str = crate::starter::LOOT;

#[test]
fn template_parses_empty_and_roundtrips() {
    let doc = TEMPLATE.replace("{{NAME}}", "Lame");
    assert_eq!(parse(&doc), Loot::default());
    let loot = Loot {
        credentials: vec![Credential {
            service: "ssh".into(),
            username: "bob".into(),
            secret: "pa|ss word".into(),
            source: "config.php".into(),
        }],
        users: vec!["bob".into(), "alice".into()],
        hashes: vec![HashEntry { user: "root".into(), hash: "$6$abc$def".into(), kind: "sha512crypt".into(), cracked: String::new() }],
        user_flag: "0123456789abcdef0123456789abcdef".into(),
        root_flag: String::new(),
    };
    let out = render(&doc, &loot);
    assert_eq!(parse(&out), loot);
    // Untouched content survives, sections stay in place.
    assert!(out.contains("## Interesting Files"));
    assert!(out.contains("> Kept out of git"));
    assert!(out.contains("| ssh | bob | pa\\|ss word | config.php |"));
    let creds = out.find("## Credentials").unwrap();
    let users = out.find("## Users").unwrap();
    assert!(creds < users && out[creds..users].contains("| ssh |"));
    // Rendering twice is stable.
    assert_eq!(render(&out, &loot), out);
}

#[test]
fn hand_written_text_in_sections_is_kept() {
    let doc = "# Loot\n\n## Users\n\nFound via SMB null session:\n- bob\n\nmore notes\n";
    let loot = Loot { users: vec!["bob".into(), "carol".into()], ..Default::default() };
    let out = render(doc, &loot);
    assert!(out.contains("Found via SMB null session:\n- bob\n- carol\n\nmore notes"), "{out}");
    assert!(out.contains("## Credentials") && out.contains("## Flags"));
}

#[test]
fn save_cleans_values_and_marks_owned() {
    let dir = tempfile::tempdir().unwrap();
    let v = Vault::open(dir.path()).unwrap();
    boxes::create(
        &v,
        NewBox {
            name: "Lame".into(),
            ip: "10.10.10.3".into(),
            domain: String::new(),
            hosts: vec![],
            os: Os::Linux,
            difficulty: Difficulty::Easy,
            profile: Profile::Parrot,
            vars: BTreeMap::new(),
        },
    )
    .unwrap();
    let loot = Loot {
        credentials: vec![Credential {
            service: "ftp\u{1b}[31m".into(),
            username: "bob\nx".into(),
            secret: "s\u{202E}ecret".into(),
            source: String::new(),
        }],
        user_flag: "0123456789abcdef0123456789abcdef".into(),
        ..Default::default()
    };
    let view = save(&v, "Lame", &loot).unwrap();
    assert_eq!(view.owned, ["user"]);
    assert_eq!(
        view.loot.credentials[0],
        Credential { service: "ftp".into(), username: "bob x".into(), secret: "secret".into(), source: String::new() }
    );
    let b = boxes::get(&v, "Lame").unwrap();
    assert!(b.meta.user_owned.is_some());
    let tl = v.read_note(&b.timeline).unwrap();
    assert!(tl.contains("**User owned.**"));
    assert!(!tl.contains("0123456789abcdef"), "flag never copied to the timeline");

    let bad = Loot { root_flag: "x; rm -rf /".into(), ..Default::default() };
    assert!(save(&v, "Lame", &bad).is_err());
}

proptest::proptest! {
    /// A hand-edited loot.md never crashes parsing or re-rendering.
    #[test]
    fn parse_and_render_never_panic(doc in "(## (Credentials|Users|Hashes|Flags)|\\|[^\n]{0,30}|- [^\n]{0,20}|[^\n]{0,30})(\n(## (Credentials|Users|Hashes|Flags)|\\|[^\n]{0,30}|- [^\n]{0,20}|[^\n]{0,30})){0,15}") {
        let loot = parse(&doc);
        let _ = render(&doc, &loot);
    }
}
