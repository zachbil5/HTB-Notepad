//! Playbook tests: parsing, the guide, step progress, saving commands, and
//! the starter playbooks.

use std::collections::BTreeMap;

use crate::boxes::{self, Difficulty, NewBox, Os, Phase, Profile};
use crate::references;
use crate::vault::Vault;

use super::parse::{has_command, load_all, parse};
use super::*;

const PB: &str = "---\ntype: playbook\nid: web\nservices: [http, https]\nports: [8080]\n---\n# Web service\n\nIntro text.\n\n## What is it built with?\nwhy: Versions matter.\nlearn: [owasp-wstg, nope, 0xdf]\n\n## What is it built with?\n\n```bash\n# placeholder only\n```\n\n## Hidden content?\n\n````bash\ncurl -s http://{{DOMAIN}}:{{PORT}}/ -H 'X: ```'\n````\n\nTrailing notes.\n";

fn setup() -> (tempfile::TempDir, Vault) {
    let dir = tempfile::tempdir().unwrap();
    let v = Vault::open(dir.path()).unwrap();
    v.create_folder("", "playbooks").unwrap();
    v.create_file("playbooks/web.md", PB).unwrap();
    boxes::create(
        &v,
        NewBox {
            name: "Lame".into(),
            ip: "10.10.10.3".into(),
            domain: "lame.htb".into(),
            hosts: vec![],
            os: Os::Linux,
            difficulty: Difficulty::Easy,
            profile: Profile::Parrot,
            vars: BTreeMap::new(),
        },
    )
    .unwrap();
    crate::services::import(&v, "Lame", "Nmap scan report for 10.10.10.3\n80/tcp open http Apache\n", "test").unwrap();
    (dir, v)
}

#[test]
fn parses_steps() {
    let pb = parse("playbooks/web.md", PB).unwrap();
    assert_eq!(pb.title, "Web service");
    let ids: Vec<_> = pb.steps.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, ["what-is-it-built-with", "what-is-it-built-with-2", "hidden-content"]);
    assert_eq!(pb.steps[0].learn, ["owasp-wstg", "nope", "0xdf"]);
    assert!(!has_command(&pb.steps[1].cmd));
    assert!(pb.steps[2].cmd.contains("H 'X: ```'"));
}

#[test]
fn guide_renders_and_gates_references() {
    let (_d, v) = setup();
    let g = guide(&v, "Lame", "boxes/Lame/services/80-http.md").unwrap();
    assert_eq!(g.context, "service");
    assert_eq!(g.playbooks.len(), 1);
    let steps = &g.playbooks[0].steps;
    let cmd = steps[2].cmd.as_ref().unwrap();
    assert_eq!(cmd.text, "curl -s http://lame.htb:80/ -H 'X: ```'");
    assert!(cmd.missing.is_empty());
    let learn = &steps[0].learn;
    assert!(learn[0].known && learn[0].available);
    assert!(!learn[1].known);
    assert!(learn[2].retired_only && !learn[2].available, "writeups hidden on active boxes");

    // Box context shows phase playbooks only (none here).
    let g = guide(&v, "Lame", "boxes/Lame/box.md").unwrap();
    assert_eq!(g.context, "box");
    assert!(g.playbooks.is_empty());
}

#[test]
fn step_state_roundtrip() {
    let (_d, v) = setup();
    let note = "boxes/Lame/services/80-http.md";
    set_step_state(&v, note, "web_hidden-content", StepState::Found).unwrap();
    let g = guide(&v, "Lame", note).unwrap();
    assert_eq!(g.playbooks[0].steps[2].state, StepState::Found);
    set_step_state(&v, note, "web_hidden-content", StepState::Todo).unwrap();
    assert!(!v.read_note(note).unwrap().contains("web_hidden-content"));
    assert!(set_step_state(&v, "Welcome.md", "web_x", StepState::Done).is_err());
    assert!(set_step_state(&v, note, "../x", StepState::Done).is_err());
}

#[test]
fn set_command_edits_only_that_step() {
    let (_d, v) = setup();
    set_step_command(&v, "web", "what-is-it-built-with", "whatweb http://{{DOMAIN}}").unwrap();
    set_step_command(&v, "web", "what-is-it-built-with-2", "echo `id`").unwrap();
    let doc = v.read_note("playbooks/web.md").unwrap();
    assert!(doc.contains("learn: [owasp-wstg, nope, 0xdf]\n\n```bash\nwhatweb http://{{DOMAIN}}\n```\n\n## What"), "{doc}");
    assert!(doc.contains("```bash\necho `id`\n```"), "{doc}");
    assert!(!doc.contains("placeholder only"));
    assert!(doc.ends_with("Trailing notes.\n"));
    // Clearing removes the block.
    set_step_command(&v, "web", "what-is-it-built-with", "").unwrap();
    assert!(!v.read_note("playbooks/web.md").unwrap().contains("whatweb"));
    assert!(set_step_command(&v, "web", "hidden-content", "a\u{202E}b").is_err());
}

#[test]
fn set_command_keeps_crlf_and_every_other_byte() {
    // A playbook saved with Windows line endings (Notepad, git autocrlf)
    // stays CRLF when a command is added, replaced or removed.
    let (_d, v) = setup();
    let crlf = PB.replace('\n', "\r\n").replace("Trailing notes.", "stray\r\r\nTrailing notes.");
    v.write_note("playbooks/web.md", &crlf).unwrap();
    let crlf_only = |doc: &str| doc.matches('\n').count() == doc.matches("\r\n").count();

    set_step_command(&v, "web", "what-is-it-built-with", "whatweb {{IP}}").unwrap(); // insert
    let doc = v.read_note("playbooks/web.md").unwrap();
    assert!(crlf_only(&doc), "{doc:?}");
    assert!(doc.contains("learn: [owasp-wstg, nope, 0xdf]\r\n\r\n```bash\r\nwhatweb {{IP}}\r\n```\r\n"), "{doc:?}");
    assert!(doc.contains("stray\r\r\n"), "a stray '\\r' is kept");

    set_step_command(&v, "web", "what-is-it-built-with-2", "id").unwrap(); // replace
    set_step_command(&v, "web", "what-is-it-built-with", "").unwrap(); // remove
    let doc = v.read_note("playbooks/web.md").unwrap();
    assert!(crlf_only(&doc), "{doc:?}");
    assert!(!doc.contains("whatweb") && doc.contains("```bash\r\nid\r\n```"), "{doc:?}");
    // Everything outside those two steps' blocks is byte for byte the same.
    let cut = crlf.find("## What is it built with?\r\n\r\n```").unwrap();
    assert!(doc.starts_with(&crlf[..cut]), "{doc:?}");
    assert!(doc.ends_with(&crlf[crlf.find("## Hidden content?").unwrap()..]), "{doc:?}");
}

#[test]
fn seeds_parse_cleanly_and_match() {
    let dir = tempfile::tempdir().unwrap();
    let v = Vault::open(dir.path()).unwrap();
    let seeded = crate::starter::seed(&v).unwrap();
    assert_eq!(seeded, crate::starter::seed_paths().count());
    assert_eq!(crate::starter::seed(&v).unwrap(), 0, "never overwrites");
    let (all, errors) = load_all(&v);
    assert!(errors.is_empty(), "{errors:?}");
    for pb in &all {
        assert!(!pb.steps.is_empty(), "{} has no steps", pb.id);
        for s in &pb.steps {
            for id in &s.learn {
                assert!(references::find(id).is_some(), "{}: unknown reference {id}", pb.id);
            }
        }
    }
    for phase in [Phase::Recon, Phase::Enum, Phase::Foothold, Phase::Privesc, Phase::Retro] {
        assert!(all.iter().any(|p| p.phases.iter().any(|x| x == phase.as_str())), "no playbook for {phase:?}");
    }
    assert!(!boxes::profile_vars(&v, Profile::Parrot).is_empty());
}

proptest::proptest! {
    /// A hand-written playbook is an error at worst, never a crash.
    #[test]
    fn playbook_parse_never_panics(doc in "((---|## [^\n]{0,20}|# [^\n]{0,10}|```[a-z]{0,4}|````|why: [^\n]{0,10}|learn: [^\n]{0,15}|hint: [^\n]{0,15}|[^\n]{0,20})\n){0,15}") {
        let _ = parse("playbooks/x.md", &doc);
    }

    /// Saving a command changes only that step's code block: every line
    /// outside it is still there, byte for byte ('\r's included), in order.
    #[test]
    fn saving_a_command_keeps_other_lines(
        doc in "((## [^\r\n]{0,12}|why: [^\r\n]{0,10}|```|```bash|[^\r\n]{0,16})\r?\n){0,12}",
        cmd in "[a-z {}]{0,12}",
    ) {
        let dir = tempfile::tempdir().unwrap();
        let v = Vault::open(dir.path()).unwrap();
        v.create_folder("", "playbooks").unwrap();
        let doc = format!("---\ntype: playbook\nid: p\n---\n## First\n{doc}");
        v.create_file("playbooks/p.md", &doc).unwrap();
        let step = parse("playbooks/p.md", &doc).unwrap().steps.remove(0);
        if set_step_command(&v, "p", &step.id, &cmd).is_ok() {
            let after = v.read_note("playbooks/p.md").unwrap();
            // Split on '\n' alone: `lines()` would hide a lost '\r'.
            let mut rest = after.split('\n');
            for (i, line) in doc.split('\n').enumerate() {
                if step.fence.is_some_and(|(a, b)| (a..=b).contains(&i)) {
                    continue; // the block being replaced
                }
                proptest::prop_assert!(rest.any(|l| l == line), "lost line {i}: {line:?}");
            }
        }
    }

    /// Adding the starter hints only ever inserts lines: whatever you wrote
    /// in a playbook is still there, byte for byte (line endings and stray
    /// '\r's included), in order, afterwards.
    #[test]
    fn adding_hints_only_inserts(doc in "((## [^\n]{0,20}|## Is anonymous login allowed\\?|why: [^\n]{0,10}|hint: [^\n]{0,10}|```|[^\n]{0,20})\n){0,12}") {
        let dir = tempfile::tempdir().unwrap();
        let v = Vault::open(dir.path()).unwrap();
        v.create_folder("", "playbooks").unwrap();
        let doc = format!("---\ntype: playbook\nid: ftp\n---\n{doc}");
        v.create_file("playbooks/ftp.md", &doc).unwrap();
        let _ = add_starter_hints(&v);
        let after = v.read_note("playbooks/ftp.md").unwrap();
        // Split on '\n' alone: `lines()` would hide a lost '\r'.
        let mut rest = after.split('\n');
        for line in doc.split('\n') {
            proptest::prop_assert!(rest.any(|l| l == line), "lost {line:?}");
        }
    }
}
