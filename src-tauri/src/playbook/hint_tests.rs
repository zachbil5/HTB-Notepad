//! Hint ladder tests: parsing `hint:` lines, what the guide lets the panel
//! see, the reveal rules behind the independence count, and adding the
//! starter hints to an existing vault (docs/features.md#hint-ladder).

use std::collections::BTreeMap;

use crate::boxes::{self, Difficulty, NewBox, Os, Profile};
use crate::vault::Vault;

use super::parse::{parse, MAX_HINTS};
use super::*;

const NOTE: &str = "boxes/Lame/services/21-ftp.md";
const PB: &str = "---\ntype: playbook\nid: ftp\nports: [21]\n---\n# FTP\n\n## Anonymous?\nwhy: Common.\nhint: First?\nlearn: [hacktricks]\nhint: Second.\n\n```bash\nftp {{IP}}\n```\n\n## No hints here\nwhy: Plain.\n\n```bash\nls\n```\n\n## Hints, no command\nhint: Only one.\n";

fn setup() -> (tempfile::TempDir, Vault) {
    let dir = tempfile::tempdir().unwrap();
    let v = Vault::open(dir.path()).unwrap();
    v.create_folder("", "playbooks").unwrap();
    v.create_file("playbooks/ftp.md", PB).unwrap();
    let input = NewBox {
        name: "Lame".into(),
        ip: "10.10.10.3".into(),
        domain: String::new(),
        hosts: vec![],
        os: Os::Linux,
        difficulty: Difficulty::Easy,
        profile: Profile::Parrot,
        vars: BTreeMap::new(),
    };
    boxes::create(&v, input).unwrap();
    crate::services::import(&v, "Lame", "Nmap scan report for 10.10.10.3\n21/tcp open ftp vsftpd\n", "test").unwrap();
    (dir, v)
}

fn first_step(v: &Vault) -> guide::StepView {
    guide(v, "Lame", NOTE).unwrap().playbooks.remove(0).steps.remove(0)
}

#[test]
fn parses_hints_in_order_and_caps_them() {
    let pb = parse("playbooks/ftp.md", PB).unwrap();
    assert_eq!(pb.steps[0].hints, ["First?", "Second."]);
    assert_eq!(pb.steps[0].learn, ["hacktricks"], "hints don't disturb other fields");
    assert!(pb.steps[1].hints.is_empty());
    let many = format!("## Q\n{}", "hint: h\n".repeat(MAX_HINTS + 3));
    assert_eq!(parse("playbooks/x.md", &many).unwrap().steps[0].hints.len(), MAX_HINTS);
    // A hint line inside the command block is part of the command, not a hint.
    let fenced = "## Q\n\n```bash\nhint: not a hint\n```\n";
    assert!(parse("playbooks/x.md", fenced).unwrap().steps[0].hints.is_empty());
}

#[test]
fn guide_reveals_one_rung_at_a_time_and_holds_the_command_back() {
    let (_d, v) = setup();
    let s = first_step(&v);
    assert_eq!((s.hint_rungs, s.hints_revealed), (3, 0), "two hints plus your command");
    assert!(s.hints.is_empty() && s.cmd_hidden && s.cmd.is_none() && s.template.is_empty());

    reveal_hint(&v, NOTE, &s.key, 1).unwrap();
    let s = first_step(&v);
    assert_eq!(s.hints, ["First?"]);
    reveal_hint(&v, NOTE, &s.key, 2).unwrap();
    let s = first_step(&v);
    assert_eq!(s.hints.len(), 2);
    assert!(s.cmd_hidden, "the command is its own rung");
    reveal_hint(&v, NOTE, &s.key, 3).unwrap();
    let s = first_step(&v);
    assert!(!s.cmd_hidden);
    assert_eq!(s.cmd.unwrap().text, "ftp 10.10.10.3");

    // Steps without hints work as they always did.
    let g = guide(&v, "Lame", NOTE).unwrap();
    let plain = &g.playbooks[0].steps[1];
    assert_eq!(plain.hint_rungs, 0);
    assert!(!plain.cmd_hidden && plain.cmd.is_some());
    // Hints but no command: the ladder is just the hints.
    assert_eq!(g.playbooks[0].steps[2].hint_rungs, 1);
}

#[test]
fn a_finished_step_shows_everything_and_keeps_its_count() {
    let (_d, v) = setup();
    let key = first_step(&v).key;
    set_step_state(&v, NOTE, &key, StepState::Done).unwrap();
    let s = first_step(&v);
    assert_eq!(s.hints.len(), 2);
    assert!(!s.cmd_hidden && s.cmd.is_some());
    assert_eq!(s.hints_revealed, 0, "solved without hints");
}

#[test]
fn reveals_only_go_up_one_rung_at_a_time() {
    let (_d, v) = setup();
    let key = first_step(&v).key;
    assert!(reveal_hint(&v, NOTE, &key, 2).is_err(), "can't skip a rung");
    reveal_hint(&v, NOTE, &key, 1).unwrap();
    reveal_hint(&v, NOTE, &key, 1).unwrap(); // a repeat is a no-op
    assert!(v.read_note(NOTE).unwrap().contains(&format!("{key}: 1")));
    for rung in 2..=MAX_HINTS + 1 {
        reveal_hint(&v, NOTE, &key, rung).unwrap();
    }
    assert!(reveal_hint(&v, NOTE, &key, MAX_HINTS + 2).is_err());
    assert!(reveal_hint(&v, "Welcome.md", &key, 1).is_err());
    assert!(reveal_hint(&v, NOTE, "../x", 1).is_err());
    // Step states and hint counts live side by side without touching each other.
    set_step_state(&v, NOTE, &key, StepState::Found).unwrap();
    let s = first_step(&v);
    assert_eq!((s.state, s.hints_revealed), (StepState::Found, 3), "clamped to this step's rungs");
}

#[test]
fn hand_edited_counts_are_clamped_or_ignored() {
    let (_d, v) = setup();
    let doc = v.read_note(NOTE).unwrap().replacen("---\n", "---\nhints:\n  ftp_anonymous: 99\n  ftp_hints-no-command: lots\n", 1);
    v.write_note(NOTE, &doc).unwrap();
    let g = guide(&v, "Lame", NOTE).unwrap();
    assert_eq!(g.playbooks[0].steps[0].hints_revealed, 3);
    assert_eq!(g.playbooks[0].steps[2].hints_revealed, 0);
}

#[test]
fn starter_hints_merge_into_an_older_vault() {
    let dir = tempfile::tempdir().unwrap();
    let v = Vault::open(dir.path()).unwrap();
    crate::starter::seed(&v).unwrap();
    // Make the vault look like one seeded before hints existed, with one
    // step of your own and one step that already has your own hint.
    let path = "playbooks/ftp.md";
    let old: String = v.read_note(path).unwrap().lines().filter(|l| !l.starts_with("hint:")).map(|l| format!("{l}\n")).collect();
    let old = old.replace("## Is anonymous login allowed?\n", "## Is anonymous login allowed?\nhint: My own nudge.\n");
    let old = old + "\n## My own question?\nwhy: Mine.\n\n```bash\nmy command\n```\n";
    v.write_note(path, &old).unwrap();

    let added = add_starter_hints(&v).unwrap();
    assert!(added > 0);
    let doc = v.read_note(path).unwrap();
    let pb = parse(path, &doc).unwrap();
    assert_eq!(pb.steps[0].hints, ["My own nudge."], "your own hints are kept");
    assert_eq!(pb.steps[1].hints.len(), 3);
    let mine = pb.steps.last().unwrap();
    assert!(mine.hints.is_empty() && mine.cmd == "my command", "your own step is untouched");
    assert_eq!(add_starter_hints(&v).unwrap(), 0, "running it again changes nothing");
}

#[test]
fn starter_hints_keep_crlf_line_endings() {
    // A playbook saved with Windows line endings (Notepad, git autocrlf)
    // stays CRLF throughout, and none of your lines change. CI's property
    // test once found `lines()` + `join("\n")` turning it into LF.
    let dir = tempfile::tempdir().unwrap();
    let v = Vault::open(dir.path()).unwrap();
    crate::starter::seed(&v).unwrap();
    let path = "playbooks/ftp.md";
    let lf: String = v.read_note(path).unwrap().lines().filter(|l| !l.starts_with("hint:")).map(|l| format!("{l}\n")).collect();
    let old = lf.replace('\n', "\r\n") + "stray\r\r\n";
    v.write_note(path, &old).unwrap();

    assert!(add_starter_hints(&v).unwrap() > 0);
    let doc = v.read_note(path).unwrap();
    assert_eq!(doc.matches('\n').count(), doc.matches("\r\n").count(), "no bare LF lines");
    assert!(doc.ends_with("stray\r\r\n"), "a stray '\\r' is kept");
    let mut rest = doc.split('\n');
    for line in old.split('\n') {
        assert!(rest.any(|l| l == line), "lost {line:?}");
    }
    assert_eq!(parse(path, &doc).unwrap().steps[0].hints.len(), MAX_HINTS);
    assert_eq!(add_starter_hints(&v).unwrap(), 0, "running it again changes nothing");
}

#[test]
fn starter_hints_are_nudges_not_commands() {
    for (path, content) in crate::starter::playbooks() {
        let pb = parse(path, content).unwrap();
        for s in &pb.steps {
            if pb.id != "retrospective" {
                assert_eq!(s.hints.len(), MAX_HINTS, "{path}: {:?} needs a full ladder", s.ask);
            }
            for h in &s.hints {
                assert!(!h.contains('`') && !h.contains("{{") && !h.contains(" -"), "{path}: hint reads like a command: {h}");
            }
        }
    }
}

#[test]
fn usage_counts_steps_solved_cold_and_with_hints() {
    let (_d, v) = setup();
    let notes = [NOTE.to_string()];
    let key = |i: usize| guide(&v, "Lame", NOTE).unwrap().playbooks[0].steps[i].key.clone();
    let (anon, plain, one) = (key(0), key(1), key(2));
    let counts = || {
        let u = usage(&v, &notes);
        u.first().map(|p| (p.cold, p.hinted, p.hints, p.skipped))
    };
    assert_eq!(counts(), None, "nothing marked or revealed yet");
    // A rung revealed counts as help even before the step is finished.
    reveal_hint(&v, NOTE, &anon, 1).unwrap();
    assert_eq!(counts(), Some((0, 0, 1, 0)));

    reveal_hint(&v, NOTE, &anon, 2).unwrap();
    set_step_state(&v, NOTE, &anon, StepState::Found).unwrap();
    set_step_state(&v, NOTE, &one, StepState::Done).unwrap();
    // A step with no ladder isn't cold or hinted: it never offered help.
    set_step_state(&v, NOTE, &plain, StepState::Done).unwrap();
    assert_eq!(counts(), Some((1, 1, 2, 0)));

    // Revealing then skipping is help taken, but not a solved step.
    set_step_state(&v, NOTE, &one, StepState::Todo).unwrap();
    reveal_hint(&v, NOTE, &one, 1).unwrap();
    set_step_state(&v, NOTE, &one, StepState::Skipped).unwrap();
    assert_eq!(counts(), Some((0, 1, 3, 1)));
    // One rung is enough to count as needing help.
    set_step_state(&v, NOTE, &one, StepState::Done).unwrap();
    assert_eq!(counts(), Some((0, 2, 3, 0)));
}
