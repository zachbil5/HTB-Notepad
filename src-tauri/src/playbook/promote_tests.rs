//! Promotion tests: reading lessons from retro.md, adding them as steps or
//! hints, refusing anything else, and keeping the playbook's bytes
//! (docs/features.md#lessons-into-playbooks).

use std::collections::BTreeMap;

use crate::boxes::{self, BoxPatch, Difficulty, NewBox, Os, Phase, Profile};
use crate::vault::Vault;

use super::parse::{load_all, MAX_HINTS};
use super::*;

const WEB: &str = "---\ntype: playbook\nid: web\nports: [80]\n---\n# Web\n\n## Uploads?\nwhy: Common.\nhint: One.\n\n```bash\ncurl x\n```\n\nTrailing notes.\n";
const RETRO: &str = "## Playbook changes\n\nWhich questions would you add?\n\n- Upload a known test file to verify the path\n  * [ ] Check   robots.txt  \n1. Upload a known test file to verify the path\n- [[ ]]\n\n```\n- not a lesson\n```\n\n## Next time I will\n\n- Not a playbook change\n";

fn setup() -> (tempfile::TempDir, Vault) {
    let dir = tempfile::tempdir().unwrap();
    let v = Vault::open(dir.path()).unwrap();
    v.create_folder("", "playbooks").unwrap();
    v.create_file("playbooks/web.md", WEB).unwrap();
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
    boxes::update(&v, "Lame", BoxPatch { phase: Some(Phase::Retro), ..Default::default() }).unwrap();
    v.write_note("boxes/Lame/retro.md", RETRO).unwrap();
    (dir, v)
}

const UPLOAD: &str = "Upload a known test file to verify the path";

#[test]
fn reads_only_list_items_under_playbook_changes() {
    assert_eq!(boxes::playbook_changes(RETRO), [UPLOAD, "Check robots.txt"]);
    assert!(boxes::playbook_changes("# x\n- no section\n").is_empty());
}

#[test]
fn a_lesson_becomes_a_new_last_step_once() {
    let (_d, v) = setup();
    let l = lessons(&v, "Lame").unwrap();
    assert_eq!(l.retro.as_deref(), Some("boxes/Lame/retro.md"));
    assert!(l.lessons.iter().all(|x| x.added_to.is_none()));

    assert_eq!(promote(&v, "Lame", UPLOAD, "web", None).unwrap(), "Web");
    let doc = v.read_note("playbooks/web.md").unwrap();
    // Everything before is untouched; the step is appended with its source.
    assert!(doc.starts_with(WEB), "{doc}");
    assert!(doc.ends_with(&format!("\n## {UPLOAD}\nwhy: From the Lame retrospective.\n")), "{doc}");
    let (all, _) = load_all(&v);
    let last = all[0].steps.last().unwrap();
    assert_eq!((last.ask.as_str(), last.id.as_str()), (UPLOAD, "upload-a-known-test-file-to-verify-the-path"));
    assert!(all[0].steps[0].cmd.contains("curl x"), "the step before keeps its command");

    // Now marked as added, and refused a second time (any playbook).
    let l = lessons(&v, "Lame").unwrap();
    assert_eq!(l.lessons[0].added_to.as_deref(), Some("Web"));
    assert!(matches!(promote(&v, "Lame", UPLOAD, "web", Some("uploads")), Err(crate::error::AppError::Exists(_))));
}

#[test]
fn a_lesson_becomes_a_hint_until_the_ladder_is_full() {
    let (_d, v) = setup();
    promote(&v, "Lame", "Check robots.txt", "web", Some("uploads")).unwrap();
    let (all, _) = load_all(&v);
    assert_eq!(all[0].steps[0].hints, ["One.", "Check robots.txt"], "added after the existing hints");
    assert_eq!(lessons(&v, "Lame").unwrap().lessons[1].added_to.as_deref(), Some("Web"));

    // Fill the ladder by hand; one more is refused.
    let doc = v.read_note("playbooks/web.md").unwrap().replace("hint: Check robots.txt\n", "hint: Check robots.txt\nhint: Three.\n");
    v.write_note("playbooks/web.md", &doc).unwrap();
    assert_eq!(load_all(&v).0[0].steps[0].hints.len(), MAX_HINTS);
    assert!(!lessons(&v, "Lame").unwrap().playbooks[0].steps[0].can_hint);
    assert!(promote(&v, "Lame", UPLOAD, "web", Some("uploads")).is_err());
}

#[test]
fn only_the_boxs_own_lessons_are_accepted() {
    let (_d, v) = setup();
    for (text, pb, step) in [
        ("Something I never wrote", "web", None),
        ("Not a playbook change", "web", None),
        (UPLOAD, "nope", None),
        (UPLOAD, "web", Some("nope")),
    ] {
        assert!(promote(&v, "Lame", text, pb, step).is_err(), "{text} → {pb}/{step:?}");
    }
    assert_eq!(v.read_note("playbooks/web.md").unwrap(), WEB, "nothing written");
    assert!(promote(&v, "../x", UPLOAD, "web", None).is_err());
}

#[test]
fn crlf_playbooks_stay_crlf() {
    let (_d, v) = setup();
    let crlf = WEB.replace('\n', "\r\n");
    v.write_note("playbooks/web.md", &crlf).unwrap();
    promote(&v, "Lame", UPLOAD, "web", None).unwrap();
    promote(&v, "Lame", "Check robots.txt", "web", Some("uploads")).unwrap();
    let doc = v.read_note("playbooks/web.md").unwrap();
    assert_eq!(doc.matches('\n').count(), doc.matches("\r\n").count(), "no bare LF lines: {doc:?}");
}
