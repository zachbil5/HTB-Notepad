//! Command-layer tests: the write lock, and the contract between Rust's JSON
//! responses and the TypeScript interfaces in src/lib/api/types.ts.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::boxes::{self, LogKind, NewBox};
use crate::inbox::Inbox;
use crate::loot::{self, Loot};
use crate::scan;
use crate::services;
use crate::vault::Vault;

use super::scan::InboxStatus;
use super::state::AppState;
use super::vault::VaultInfo;

/// Field names of each `export interface Name { ... }` in api/types.ts.
fn ts_interfaces() -> std::collections::BTreeMap<String, std::collections::BTreeSet<String>> {
    let src = include_str!("../../../src/lib/api/types.ts");
    let mut out = std::collections::BTreeMap::new();
    let mut current: Option<(String, std::collections::BTreeSet<String>)> = None;
    for line in src.lines() {
        if let Some(rest) = line.strip_prefix("export interface ") {
            current = Some((rest.trim_end_matches(" {").trim().to_string(), Default::default()));
        } else if line == "}" {
            if let Some((name, fields)) = current.take() {
                out.insert(name, fields);
            }
        } else if let Some((_, fields)) = current.as_mut() {
            let t = line.strip_prefix("  ").unwrap_or("");
            let name: String = t.chars().take_while(|c| c.is_ascii_alphanumeric()).collect();
            if !name.is_empty() && t[name.len()..].trim_start_matches('?').starts_with(':') {
                fields.insert(name);
            }
        }
    }
    out
}

/// Every response the UI receives, serialised exactly as Rust sends it,
/// must have the same fields as its TypeScript interface in api/types.ts.
#[test]
fn api_types_match_rust_json() {
    use crate::export::ExportOptions;
    use crate::index::Index;
    use crate::playbook;
    use serde_json::{json, Value};

    let dir = tempfile::tempdir().unwrap();
    let v = Vault::open(dir.path()).unwrap();
    crate::starter::scaffold_if_empty(&v).unwrap();
    let mut input = NewBox {
        name: "Lame".into(),
        ip: "10.10.10.3".into(),
        domain: "lame.htb".into(),
        hosts: vec![],
        os: boxes::Os::Linux,
        difficulty: boxes::Difficulty::Easy,
        profile: boxes::Profile::Parrot,
        vars: Default::default(),
    };
    input.vars.insert("USER".into(), "makis".into());
    boxes::create(&v, input).unwrap();
    let scan_text = "Nmap scan report for 10.10.10.3\n80/tcp open http Apache httpd 2.4\n";
    let import = services::import(&v, "Lame", scan_text, "test").unwrap();
    let view = boxes::get(&v, "Lame").unwrap();
    let preview = scan::parse(scan_text).unwrap();
    let guide = playbook::guide(&v, "Lame", &view.services[0].path).unwrap();
    let mut vars = std::collections::BTreeMap::new();
    vars.insert("IP".into(), crate::template::Var { value: "10.10.10.3".into(), trusted: true });
    let rendered = crate::template::render("x {{IP}} {{NOPE}}", &vars);
    let loot_view = loot::save(
        &v,
        "Lame",
        &Loot {
            credentials: vec![loot::Credential {
                service: "ssh".into(),
                username: "makis".into(),
                secret: "pw12".into(),
                source: String::new(),
            }],
            hashes: vec![loot::HashEntry { user: "root".into(), hash: "abcd".into(), kind: "md5".into(), cracked: String::new() }],
            ..Default::default()
        },
    )
    .unwrap();
    v.create_file("techniques/SUID.md", "# SUID\n").unwrap();
    v.write_note("boxes/Lame/box.md", &(v.read_note("boxes/Lame/box.md").unwrap() + "\n[[SUID]] and apache\n")).unwrap();
    let mut index = Index::open(&v).unwrap();
    index.sync(&v).unwrap();
    let hits = index.search("apache", 5).unwrap();
    let links = index.backlinks("techniques/SUID.md").unwrap();
    let usage = index.technique_usage().unwrap();
    // A step marked found, so the usage and summary samples have playbooks and steps.
    let key = serde_json::to_value(&guide).unwrap()["playbooks"][0]["steps"][0]["key"].as_str().unwrap().to_string();
    playbook::set_step_state(&v, &view.services[0].path, &key, playbook::StepState::Found).unwrap();
    let box_usage = crate::usage::box_usage(&v, &usage, "Lame").unwrap();
    let summary = crate::summary::summarize(vec![crate::usage::box_usage(&v, &usage, "Lame").unwrap()], vec![], &usage);
    // A retrospective with one lesson, for the promotion samples.
    boxes::update(&v, "Lame", boxes::BoxPatch { phase: Some(boxes::Phase::Retro), ..Default::default() }).unwrap();
    let retro = v.read_note("boxes/Lame/retro.md").unwrap();
    v.write_note("boxes/Lame/retro.md", &retro.replace("## Playbook changes\n", "## Playbook changes\n\n- Check the upload path first\n"))
        .unwrap();
    let lessons = playbook::lessons(&v, "Lame").unwrap();
    // A mapped technique (a suggestion), an unmapped one, and a finding.
    v.write_note("techniques/SUID.md", "---\nfinding: Unnecessary SUID binary\nseverity: high\n---\n# SUID\n").unwrap();
    v.create_file("techniques/Unmapped.md", "# Unmapped\n").unwrap();
    v.write_note("boxes/Lame/box.md", &(v.read_note("boxes/Lame/box.md").unwrap() + "\n[[Unmapped]]\n")).unwrap();
    let finding = crate::findings::FindingInput { title: "Anonymous FTP".into(), source: Some("step x".into()), ..Default::default() };
    crate::findings::save(&v, "Lame", None, &finding).unwrap();
    index.sync(&v).unwrap();
    let box_findings = crate::findings::box_findings(&v, "Lame", &index.technique_usage().unwrap()).unwrap();
    let drill = crate::drills::overview(&v, "2026-11-29");
    let cards = crate::drills::session(&v, crate::drills::DECK_PORTS, "2026-11-29").unwrap();
    let graded = crate::drills::grade(&v, &cards[0].id, crate::drills::Grade::Good, "2026-11-29").unwrap();
    boxes::update(&v, "Lame", boxes::BoxPatch { retired: Some(true), ..Default::default() }).unwrap();
    let export = crate::export::build(&v, "Lame", ExportOptions { services: true, timeline: true, retro: true }).unwrap();
    let inbox_dir = tempfile::tempdir().unwrap();
    std::fs::write(inbox_dir.path().join("scan.xml"), "<nmaprun/>").unwrap();
    let files = Inbox::open(inbox_dir.path(), None).unwrap().list().unwrap();
    let status = InboxStatus { path: Some("x".into()), files, error: None };
    let info = VaultInfo { name: "v".into(), scaffolded: true };
    let dig = "lame.htb. 60 IN SOA ns.lame.htb. root.lame.htb. 1 2 3 4 5
www.lame.htb. 60 IN A 10.10.10.3
";
    let evidence_preview = crate::evidence::preview(&v, "Lame", dig).unwrap();
    let evidence_input = json!({ "tool": "dig", "target": null, "domain": null, "hosts": ["www.lame.htb"] });
    let evidence_result =
        crate::evidence::add(&v, "Lame", dig, crate::evidence::Source::Pasted, &serde_json::from_value(evidence_input.clone()).unwrap())
            .unwrap();

    let j = |x: &dyn erased::Ser| x.to_json();
    let view_json = j(&view);
    let guide_json = j(&guide);
    let step = guide_json["playbooks"][0]["steps"][0].clone();
    let loot_json = j(&loot_view);
    let preview_json = j(&preview);
    let usage_json = j(&box_usage);
    let summary_json = j(&summary);
    let samples: Vec<(&str, Value)> = vec![
        ("BoxView", view_json.clone()),
        ("BoxMeta", view_json["meta"].clone()),
        ("ServiceSummary", view_json["services"][0].clone()),
        ("ImportResult", j(&import)),
        ("ScanPreview", preview_json.clone()),
        ("ScanService", preview_json["hosts"][0]["services"][0].clone()),
        ("Guide", guide_json.clone()),
        ("PlaybookView", guide_json["playbooks"][0].clone()),
        ("StepView", step.clone()),
        ("RefView", step["learn"][0].clone()),
        ("Coverage", guide_json["coverage"].clone()),
        ("ServiceCoverage", guide_json["coverage"]["services"][0].clone()),
        ("PhaseCoverage", guide_json["coverage"]["phases"][0].clone()),
        ("Tally", guide_json["coverage"]["services"][0]["tally"].clone()),
        ("Untried", guide_json["coverage"]["services"][0]["tally"]["untried"][0].clone()),
        ("Rendered", j(&rendered)),
        ("LootView", loot_json.clone()),
        ("Loot", loot_json["loot"].clone()),
        ("Credential", loot_json["loot"]["credentials"][0].clone()),
        ("HashEntry", loot_json["loot"]["hashes"][0].clone()),
        ("SearchHit", j(&hits[0])),
        ("Backlink", j(&links[0])),
        ("TechniqueUsage", j(&usage[0])),
        ("BoxUsage", usage_json.clone()),
        ("TechniqueRef", usage_json["techniques"][0].clone()),
        ("PlaybookUsage", usage_json["playbooks"][0].clone()),
        ("LootTally", usage_json["loot"].clone()),
        ("TimelineTally", usage_json["timeline"].clone()),
        ("Summary", summary_json.clone()),
        ("BoxRow", summary_json["boxes"][0].clone()),
        ("Count", summary_json["byOs"][0].clone()),
        ("TimeStats", summary_json["timeToUser"].clone()),
        ("TechniqueCount", summary_json["techniques"][0].clone()),
        ("PlaybookTotal", summary_json["playbooks"][0].clone()),
        ("StepCount", summary_json["productiveSteps"][0].clone()),
        ("LootTotals", summary_json["loot"].clone()),
        ("Independence", summary_json["independence"].clone()),
        ("BoxIndependence", summary_json["independence"]["boxes"][0].clone()),
        ("Lessons", j(&lessons)),
        ("Lesson", j(&lessons.lessons[0])),
        ("Target", j(&lessons.playbooks[0])),
        ("TargetStep", j(&lessons.playbooks[0].steps[0])),
        ("Drill", j(&drill)),
        ("DeckInfo", j(&drill.decks[0])),
        ("Card", j(&cards[0])),
        ("Field", j(&cards[0].back[0])),
        ("Graded", j(&graded)),
        ("BoxFindings", j(&box_findings)),
        ("ReportFinding", j(&box_findings.findings[0])),
        ("Suggestion", j(&box_findings.suggestions[0])),
        ("Unmapped", j(&box_findings.unmapped[0])),
        ("Check", j(&crate::getting_started::checklist(&v)[0])),
        ("ExportPreview", j(&export)),
        ("InboxFile", j(&status.files[0])),
        ("InboxStatus", j(&status)),
        ("VaultInfo", j(&info)),
        ("EvidencePreview", j(&evidence_preview)),
        ("HostSuggestions", j(&evidence_preview.suggestions)),
        ("EvidenceResult", j(&evidence_result)),
        ("EvidenceInput", evidence_input),
        // Requests the UI sends: same field names in the other direction.
        ("ExportOptions", json!({ "services": true, "timeline": false, "retro": true })),
    ];
    // ExportOptions must deserialize from exactly the UI's fields.
    let _: ExportOptions = serde_json::from_value(samples.last().unwrap().1.clone()).unwrap();

    let ts = ts_interfaces();
    for (name, value) in &samples {
        let Value::Object(obj) = value else { panic!("{name}: sample is not an object: {value}") };
        let rust: std::collections::BTreeSet<String> = obj.keys().cloned().collect();
        let ts_fields = ts.get(*name).unwrap_or_else(|| panic!("api/types.ts has no interface {name}"));
        assert_eq!(&rust, ts_fields, "{name}: Rust JSON fields (left) vs api/types.ts (right)");
    }
}

/// Serialise any of the response types without naming each one.
mod erased {
    pub trait Ser {
        fn to_json(&self) -> serde_json::Value;
    }
    impl<T: serde::Serialize> Ser for T {
        fn to_json(&self) -> serde_json::Value {
            serde_json::to_value(self).unwrap()
        }
    }
}

#[test]
fn concurrent_changes_are_not_lost() {
    let dir = tempfile::tempdir().unwrap();
    let vault = Vault::open(dir.path()).unwrap();
    let input = NewBox {
        name: "Lame".into(),
        ip: "10.10.10.3".into(),
        domain: String::new(),
        hosts: vec![],
        os: boxes::Os::Linux,
        difficulty: boxes::Difficulty::Easy,
        profile: boxes::Profile::Parrot,
        vars: BTreeMap::new(),
    };
    boxes::create(&vault, input).unwrap();
    let state = Arc::new(AppState::default());
    *state.vault.lock().unwrap() = Some(Arc::new(vault));

    let threads: Vec<_> = (0..8)
        .map(|t| {
            let state = Arc::clone(&state);
            std::thread::spawn(move || {
                for i in 0..25 {
                    state.mutate(|v| boxes::log(v, "Lame", LogKind::Note, &format!("entry {t}-{i}"))).unwrap();
                }
            })
        })
        .collect();
    for t in threads {
        t.join().unwrap();
    }
    let timeline = state.current().unwrap().read_note("boxes/Lame/timeline.md").unwrap();
    assert_eq!(timeline.matches("entry ").count(), 200, "every entry survives");
}
