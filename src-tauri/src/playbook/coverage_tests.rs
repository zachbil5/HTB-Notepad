//! Coverage tests: services with no playbook, untried steps per service,
//! and phases passed without trying anything (docs/features.md#coverage-panel).

use std::collections::BTreeMap;

use crate::boxes::{self, BoxPatch, Difficulty, NewBox, Os, Phase, Profile};
use crate::vault::Vault;

use super::*;

const FTP: &str = "---\ntype: playbook\nid: ftp\nports: [21]\n---\n# FTP\n\n## Anonymous?\n\n## Version?\n\n## Writable?\n";
const RECON: &str = "---\ntype: playbook\nid: recon\nphases: [recon]\n---\n# Recon\n\n## All ports?\n\n## UDP?\n";
const ENUM: &str = "---\ntype: playbook\nid: enum\nphases: [enum]\n---\n# Enum\n\n## Users?\n\n## Services?\n";
const WIN: &str = "---\ntype: playbook\nid: win\nphases: [enum]\nos: [windows]\n---\n# Windows enum\n\n## Shares?\n";

fn setup() -> (tempfile::TempDir, Vault) {
    let dir = tempfile::tempdir().unwrap();
    let v = Vault::open(dir.path()).unwrap();
    v.create_folder("", "playbooks").unwrap();
    for (f, doc) in [("ftp", FTP), ("recon", RECON), ("enum", ENUM), ("win", WIN)] {
        v.create_file(&format!("playbooks/{f}.md"), doc).unwrap();
    }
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
    let scan = "Nmap scan report for 10.10.10.3\n21/tcp open ftp vsftpd\n3632/tcp open distccd\n";
    crate::services::import(&v, "Lame", scan, "test").unwrap();
    (dir, v)
}

fn cov(v: &Vault) -> serde_json::Value {
    serde_json::to_value(guide(v, "Lame", "boxes/Lame/box.md").unwrap()).unwrap()["coverage"].clone()
}

#[test]
fn services_show_untried_steps_or_no_playbook() {
    let (_d, v) = setup();
    set_step_state(&v, "boxes/Lame/services/21-ftp.md", "ftp_version", StepState::Done).unwrap();
    set_step_state(&v, "boxes/Lame/services/21-ftp.md", "ftp_writable", StepState::Skipped).unwrap();
    let c = cov(&v);
    let ftp = &c["services"][0];
    assert_eq!((ftp["port"].as_u64(), ftp["tally"]["playbooks"].as_u64(), ftp["tally"]["steps"].as_u64()), (Some(21), Some(1), Some(3)));
    // Skipped counts as tried: you decided it doesn't apply.
    assert_eq!(ftp["tally"]["untried"], serde_json::json!([{ "playbook": "FTP", "ask": "Anonymous?" }]));
    let distcc = &c["services"][1];
    assert_eq!((distcc["port"].as_u64(), distcc["tally"]["playbooks"].as_u64()), (Some(3632), Some(0)), "no playbook for distccd");
}

#[test]
fn phases_up_to_the_current_one_flag_the_skipped() {
    let (_d, v) = setup();
    // On recon: only recon is due, and it isn't "skipped" while current.
    let c = cov(&v);
    let phases: Vec<_> =
        c["phases"].as_array().unwrap().iter().map(|p| (p["phase"].clone(), p["current"].clone(), p["skipped"].clone())).collect();
    assert_eq!(phases, [(serde_json::json!("recon"), true.into(), false.into())]);

    boxes::update(&v, "Lame", BoxPatch { phase: Some(Phase::Foothold), ..Default::default() }).unwrap();
    set_step_state(&v, "boxes/Lame/box.md", "enum_users", StepState::Found).unwrap();
    let c = cov(&v);
    let p = c["phases"].as_array().unwrap();
    let row = |i: usize| {
        (p[i]["phase"].as_str().unwrap().to_string(), p[i]["skipped"].as_bool().unwrap(), p[i]["tally"]["steps"].as_u64().unwrap())
    };
    // Recon passed with nothing marked: skipped. Enum had one of two steps
    // found, so it was tried, not skipped; the
    // Windows-only playbook doesn't apply to a Linux box. Foothold has no playbook.
    assert_eq!([row(0), row(1), row(2)], [("recon".into(), true, 2), ("enum".into(), false, 2), ("foothold".into(), false, 0)]);
    assert_eq!(p.len(), 3, "privesc and retro aren't due yet");
    assert!(p[2]["current"].as_bool().unwrap());
}
