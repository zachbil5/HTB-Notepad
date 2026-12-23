//! The getting-started checklist on the Welcome page (docs/features.md#getting-started): the
//! core things to try once, each ticked off as soon as the vault shows you
//! did it. Worked out from what's already there; nothing new is stored.
//! Not here: how any of it is counted (each check asks its own module).

use serde::Serialize;

use crate::boxes;
use crate::drills;
use crate::findings;
use crate::playbook;
use crate::vault::Vault;

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Check {
    pub id: &'static str,
    pub label: &'static str,
    /// Where to do it.
    pub hint: &'static str,
    pub done: bool,
}

/// Every check, in the order you'd meet them working a box.
pub fn checklist(vault: &Vault) -> Vec<Check> {
    let boxes: Vec<boxes::BoxView> = boxes::list_names(vault).iter().filter_map(|n| boxes::get(vault, n).ok()).collect();
    let any = |f: &dyn Fn(&boxes::BoxView) -> bool| boxes.iter().any(f);
    let worked_step = |b: &boxes::BoxView| {
        let notes: Vec<String> = std::iter::once(b.notes.clone()).chain(b.services.iter().map(|s| s.path.clone())).collect();
        playbook::usage(vault, &notes).iter().any(|p| p.done + p.found > 0)
    };
    let logged_lead = |b: &boxes::BoxView| vault.read_note(&b.timeline).is_ok_and(|d| boxes::tally_timeline(&d).leads > 0);
    let has_finding = |b: &boxes::BoxView| findings::read_report(vault, &b.meta.name).is_ok_and(|f| !f.is_empty());
    let check = |id, label, hint, done| Check { id, label, hint, done };
    vec![
        check("box", "Create a box", "New box, top left (Ctrl+Shift+B)", !boxes.is_empty()),
        check("scan", "Import a scan", "Import scan in the box header (Ctrl+I)", any(&|b| !b.services.is_empty())),
        check("step", "Work through a guide step", "Mark a step Done or Found in the Guide tab", any(&worked_step)),
        check("lead", "Log a lead", "Log in the box header (Ctrl+L), then Lead", any(&logged_lead)),
        check("finding", "Add a finding to a report", "The box's Findings tab", any(&has_finding)),
        check("retro", "Write a retrospective", "Move a box to the Retro phase", any(&|b| b.retro.is_some())),
        check("drill", "Do a drill", "Drill, under Summary in the sidebar", drills::has_reviews(vault)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boxes::{BoxPatch, LogKind, NewBox, Phase};

    #[test]
    fn checks_tick_off_as_the_vault_shows_them() {
        let dir = tempfile::tempdir().unwrap();
        let v = Vault::open(dir.path()).unwrap();
        let done = |v: &Vault| checklist(v).iter().filter(|c| c.done).map(|c| c.id).collect::<Vec<_>>();
        assert!(done(&v).is_empty(), "a new vault has nothing done");

        let input: NewBox = serde_json::from_value(
            serde_json::json!({ "name": "Lame", "ip": "10.10.10.3", "os": "linux", "difficulty": "easy", "profile": "parrot" }),
        )
        .unwrap();
        boxes::create(&v, input).unwrap();
        crate::services::import(&v, "Lame", "Nmap scan report for 10.10.10.3\n21/tcp open ftp\n", "test").unwrap();
        assert_eq!(done(&v), ["box", "scan"]);

        v.create_folder("", "playbooks").unwrap();
        v.create_file("playbooks/ftp.md", "---\ntype: playbook\nid: ftp\nports: [21]\n---\n# FTP\n\n## Anonymous?\n").unwrap();
        playbook::set_step_state(&v, "boxes/Lame/services/21-ftp.md", "ftp_anonymous", playbook::StepState::Done).unwrap();
        boxes::log(&v, "Lame", LogKind::Lead, "anon works").unwrap();
        findings::save(&v, "Lame", None, &findings::FindingInput { title: "Anonymous FTP".into(), ..Default::default() }).unwrap();
        boxes::update(&v, "Lame", BoxPatch { phase: Some(Phase::Retro), ..Default::default() }).unwrap();
        crate::drills::grade(&v, "port-21-tcp", crate::drills::Grade::Good, "2026-11-30").unwrap();
        assert_eq!(done(&v), ["box", "scan", "step", "lead", "finding", "retro", "drill"]);
    }
}
