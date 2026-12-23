//! Findings tests: reading and editing a box's findings.md, the suggestions
//! from leads, found steps and mapped techniques, the markdown report, and
//! technique mappings.

use super::report::parse;
use super::*;
use crate::boxes::{Difficulty, LogKind, NewBox, Os, Profile};
use crate::playbook::StepState;

const NAME: &str = "Lame";
const PATH: &str = "boxes/Lame/findings.md";

fn setup() -> (tempfile::TempDir, Vault) {
    let dir = tempfile::tempdir().unwrap();
    let v = Vault::open(dir.path()).unwrap();
    v.create_folder("", "techniques").unwrap();
    let input = NewBox {
        name: NAME.into(),
        ip: "10.10.10.3".into(),
        domain: String::new(),
        hosts: vec![],
        os: Os::Linux,
        difficulty: Difficulty::Easy,
        profile: Profile::Parrot,
        vars: Default::default(),
    };
    boxes::create(&v, input).unwrap();
    v.create_file(
        "techniques/Password reuse.md",
        "---\nfinding: Password reuse across services\ncontrol: IA-5\nseverity: high\n---\n# Password reuse\n",
    )
    .unwrap();
    v.create_file("techniques/Kerberoasting.md", "# Kerberoasting\n").unwrap();
    (dir, v)
}

fn usage(path: &str, title: &str) -> TechniqueUsage {
    TechniqueUsage { path: path.into(), title: title.into(), boxes: vec![NAME.into()] }
}

fn techniques() -> Vec<TechniqueUsage> {
    vec![
        usage("techniques/Password reuse.md", "Password reuse"),
        usage("techniques/Kerberoasting.md", "Kerberoasting"),
        TechniqueUsage { path: "techniques/Other.md".into(), title: "Other".into(), boxes: vec!["Blue".into()] },
    ]
}

fn input(title: &str) -> FindingInput {
    FindingInput { title: title.into(), ..Default::default() }
}

#[test]
fn parses_sections_fields_and_evidence() {
    let doc = "# Lame · Findings\n\nIntro.\n\n## Anonymous FTP\nseverity: medium\ncontrol: AC-14\ntechnique: [[Anon FTP]]\nsource: lead 2026-11-14 10:05\n\nAnyone can list /pub.\n\n```\n## not a heading\n```\n\n## Weak creds\nNote: this line is evidence, not a field\n\n# Appendix\n\nNot part of a finding.\n";
    let f = parse(doc);
    assert_eq!(f.len(), 2);
    assert_eq!((f[0].title.as_str(), f[0].severity, f[0].control.as_str()), ("Anonymous FTP", Some(Severity::Medium), "AC-14"));
    assert_eq!((f[0].technique.as_deref(), f[0].source.as_deref()), (Some("Anon FTP"), Some("lead 2026-11-14 10:05")));
    assert_eq!(f[0].evidence, "Anyone can list /pub.\n\n```\n## not a heading\n```");
    assert_eq!((f[1].title.as_str(), f[1].severity), ("Weak creds", None));
    assert_eq!(f[1].evidence, "Note: this line is evidence, not a field", "an unknown key starts the evidence");
}

#[test]
fn adding_editing_and_deleting_change_only_that_finding() {
    let (_d, v) = setup();
    let first = FindingInput {
        title: "  Anonymous\nFTP ".into(),
        severity: Some(Severity::Medium),
        control: "AC-14".into(),
        technique: Some("Anon FTP".into()),
        source: Some("lead 2026-11-14 10:05".into()),
        evidence: "Anyone can list /pub.\n## looks like a heading".into(),
    };
    save(&v, NAME, None, &first).unwrap();
    assert_eq!(
        v.read_note(PATH).unwrap(),
        "# Lame · Findings\n\n## Anonymous FTP\nseverity: medium\ncontrol: AC-14\ntechnique: [[Anon FTP]]\nsource: lead 2026-11-14 10:05\n\nAnyone can list /pub.\n\\## looks like a heading\n"
    );
    save(&v, NAME, None, &input("Second")).unwrap();
    save(&v, NAME, None, &input("Third")).unwrap();
    let titles = || report::read(&v, NAME).unwrap().iter().map(|f| f.title.clone()).collect::<Vec<_>>();
    assert_eq!(titles(), ["Anonymous FTP", "Second", "Third"]);
    assert_eq!(
        report::read(&v, NAME).unwrap()[0].evidence,
        "Anyone can list /pub.\n\\## looks like a heading",
        "the escaped line stays in its section"
    );

    // Edit the middle one: the others keep their exact text.
    let before = v.read_note(PATH).unwrap();
    save(&v, NAME, Some(1), &FindingInput { severity: Some(Severity::Low), ..input("Second, edited") }).unwrap();
    let after = v.read_note(PATH).unwrap();
    assert_eq!(titles(), ["Anonymous FTP", "Second, edited", "Third"]);
    assert!(after.starts_with(&before[..before.find("## Second").unwrap()]));
    assert!(after.ends_with("## Third\n"));

    delete(&v, NAME, 0).unwrap();
    assert_eq!(titles(), ["Second, edited", "Third"]);
    assert!(v.read_note(PATH).unwrap().starts_with("# Lame · Findings\n\n## Second, edited\nseverity: low\n"));

    for bad in [
        input("  "),
        FindingInput { technique: Some("a/b".into()), ..input("x") },
        FindingInput { technique: Some("[[x]]".into()), ..input("x") },
    ] {
        assert!(save(&v, NAME, None, &bad).is_err(), "{bad:?}");
    }
    assert!(save(&v, NAME, Some(9), &input("x")).is_err());
    assert!(delete(&v, NAME, 9).is_err());
    assert!(save(&v, "../x", None, &input("x")).is_err());
}

#[test]
fn suggestions_come_from_leads_found_steps_and_mapped_techniques() {
    let (_d, v) = setup();
    boxes::log(&v, NAME, LogKind::Lead, "Anonymous FTP lets anyone read /pub").unwrap();
    boxes::log(&v, NAME, LogKind::Lead, "Writable upload dir\n\nput test.txt worked").unwrap();
    // A timeline from before leads had their name.
    let tl = v.read_note("boxes/Lame/timeline.md").unwrap();
    v.write_note("boxes/Lame/timeline.md", &format!("{tl}### 2026-11-01 09:00 · recon · finding\n\nOld style lead\n\n")).unwrap();
    v.create_folder("", "playbooks").unwrap();
    v.create_file("playbooks/recon.md", "---\ntype: playbook\nid: recon\nphases: [recon]\n---\n# Recon\n\n## Which ports are open?\n")
        .unwrap();
    playbook::set_step_state(&v, "boxes/Lame/box.md", "recon_which-ports-are-open", StepState::Found).unwrap();

    let f = box_findings(&v, NAME, &techniques()).unwrap();
    let kinds: Vec<(&str, &str)> = f.suggestions.iter().map(|s| (s.kind, s.title.as_str())).collect();
    assert_eq!(
        kinds,
        [
            ("technique", "Password reuse across services"),
            ("lead", "Old style lead"),
            ("lead", "Writable upload dir"),
            ("lead", "Anonymous FTP lets anyone read /pub"),
            ("step", ""),
        ],
        "the old lead was appended after the new ones, so it's the newest in the file"
    );
    // The first line is the title; only what follows is evidence.
    assert_eq!((f.suggestions[2].evidence.as_str(), f.suggestions[3].evidence.as_str()), ("put test.txt worked", ""));
    assert_eq!(f.suggestions[0].technique.as_deref(), Some("Password reuse"));
    assert_eq!(f.suggestions[4].evidence, "Found while working through Recon: Which ports are open?");
    assert_eq!(f.unmapped.iter().map(|u| u.title.as_str()).collect::<Vec<_>>(), ["Kerberoasting"]);
    assert_eq!(f.techniques, ["Password reuse", "Kerberoasting"]);

    // Each suggestion, once added, stops being suggested.
    for s in &f.suggestions {
        let title = if s.title.is_empty() { "Open ports".to_string() } else { s.title.clone() };
        let add = FindingInput {
            title,
            technique: s.technique.clone(),
            source: s.source.clone(),
            evidence: s.evidence.clone(),
            ..Default::default()
        };
        save(&v, NAME, None, &add).unwrap();
    }
    let f = box_findings(&v, NAME, &techniques()).unwrap();
    assert!(f.suggestions.is_empty(), "{:?}", f.suggestions);
    assert_eq!(f.findings.len(), 5);
}

#[test]
fn the_markdown_report_lists_most_severe_first_with_evidence() {
    let (_d, v) = setup();
    save(&v, NAME, None, &input("Unrated thing")).unwrap();
    save(
        &v,
        NAME,
        None,
        &FindingInput {
            severity: Some(Severity::Critical),
            control: "CM-7".into(),
            technique: Some("SUID abuse".into()),
            evidence: "find / -perm -4000\n\nworked".into(),
            ..input("SUID binary")
        },
    )
    .unwrap();
    let md = box_findings(&v, NAME, &[]).unwrap().markdown;
    assert_eq!(
        md,
        "# Lame · Findings\n\n1. **SUID binary** (Critical)\n   - Control: CM-7\n   - Technique: SUID abuse\n\n   find / -perm -4000\n\n   worked\n\n2. **Unrated thing** (Unrated)\n"
    );
    assert_eq!(box_findings(&v, NAME, &[]).unwrap().findings[0].title, "Unrated thing", "the view keeps file order");
    let (_d2, empty) = setup();
    assert_eq!(box_findings(&empty, NAME, &[]).unwrap().markdown, "# Lame · Findings\n\nNo findings yet.\n");
}

#[test]
fn mapping_a_technique_writes_only_its_three_fields() {
    let (_d, v) = setup();
    let p = "techniques/Kerberoasting.md";
    set_mapping(&v, p, "  Service account with a\ncrackable password ", "IA-5", Some(Severity::High)).unwrap();
    assert_eq!(
        v.read_note(p).unwrap(),
        "---\nfinding: \"Service account with a crackable password\"\ncontrol: IA-5\nseverity: high\n---\n# Kerberoasting\n"
    );
    let f = box_findings(&v, NAME, &techniques()).unwrap();
    assert!(f.unmapped.is_empty());
    assert_eq!(f.suggestions.iter().filter(|s| s.kind == "technique").count(), 2);

    set_mapping(&v, p, "", "kept?", Some(Severity::Low)).unwrap();
    assert!(v.read_note(p).unwrap().starts_with("---\nfinding:\ncontrol:\nseverity:\n---\n# Kerberoasting\n"));
    for bad in ["boxes/Lame/box.md", "techniques/sub/x.md", "techniques/../boxes/Lame/box.md", "Welcome.md"] {
        assert!(set_mapping(&v, bad, "x", "", None).is_err(), "{bad}");
    }
}

proptest::proptest! {
    /// Adding a finding to any findings.md only appends: every line already
    /// there survives, byte for byte, in order.
    #[test]
    fn adding_a_finding_keeps_every_line(doc in "((## [^\r\n]{0,12}|# [^\r\n]{0,8}|severity: [a-z]{0,6}|```|[^\r\n]{0,16})\r?\n){0,12}") {
        let (_d, v) = setup();
        v.write_note(PATH, &doc).unwrap();
        save(&v, NAME, None, &input("Added")).unwrap();
        let after = v.read_note(PATH).unwrap();
        let mut rest = after.split('\n');
        for line in doc.split('\n').filter(|l| !l.is_empty()) {
            proptest::prop_assert!(rest.any(|l| l == line), "lost {line:?}");
        }
        proptest::prop_assert!(report::read(&v, NAME).unwrap().iter().any(|f| f.title == "Added"));
    }
}
