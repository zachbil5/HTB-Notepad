use super::*;
use crate::loot::LootTally;
use crate::playbook::PlaybookUsage;
use crate::services::ServiceSummary;

fn meta(name: &str, difficulty: Difficulty, os: Os, user: Option<&str>, root: Option<&str>) -> BoxMeta {
    BoxMeta {
        name: name.into(),
        ip: None,
        domain: None,
        hosts: vec![],
        os,
        difficulty,
        phase: if root.is_some() { Phase::Retro } else { Phase::Foothold },
        profile: boxes::Profile::Parrot,
        user_owned: user.map(Into::into),
        root_owned: root.map(Into::into),
        retired: false,
        created: Some("2026-11-01T10:00:00+00:00".into()),
        vars: Default::default(),
    }
}

fn service(port: u16, name: &str) -> ServiceSummary {
    ServiceSummary { path: format!("s/{port}.md"), port, proto: "tcp".into(), service: name.into(), banner: String::new() }
}

fn pb(id: &str, done: usize, found_asks: &[&str]) -> PlaybookUsage {
    PlaybookUsage {
        id: id.into(),
        title: id.to_uppercase(),
        path: format!("playbooks/{id}.md"),
        steps: 5,
        done,
        found: found_asks.len(),
        skipped: 0,
        found_asks: found_asks.iter().map(|s| s.to_string()).collect(),
        cold: 0,
        hinted: 0,
        hints: 0,
    }
}

fn usage(
    meta: BoxMeta,
    playbooks: Vec<PlaybookUsage>,
    services: Vec<ServiceSummary>,
    loot: LootTally,
    timeline: TimelineTally,
) -> BoxUsage {
    BoxUsage { meta, techniques: vec![], playbooks, services, loot, timeline }
}

fn technique(title: &str, boxes: &[&str]) -> TechniqueUsage {
    TechniqueUsage { path: format!("techniques/{title}.md"), title: title.into(), boxes: boxes.iter().map(|b| b.to_string()).collect() }
}

fn sample() -> Summary {
    let lame = usage(
        meta("Lame", Difficulty::Easy, Os::Linux, Some("2026-11-01T12:00:00+00:00"), Some("2026-11-01T13:30:00+00:00")),
        vec![pb("recon", 3, &["Which ports?"]), pb("smb", 1, &["Anonymous shares?"])],
        vec![service(139, "netbios-ssn"), service(445, "microsoft-ds"), service(22, "ssh")],
        LootTally { credentials: 1, users: 2, hashes: 2, cracked: 1, user_flag: true, root_flag: true },
        TimelineTally { entries: 10, leads: 3, dead_ends: 2 },
    );
    let blue = usage(
        meta("Blue", Difficulty::Easy, Os::Windows, Some("2026-11-01T11:00:00+00:00"), None),
        vec![pb("recon", 2, &["Which ports?"])],
        // Two ports with the same service still count once for this box.
        vec![service(445, "microsoft-ds"), service(49152, "msrpc"), service(49153, "msrpc")],
        LootTally { user_flag: true, ..Default::default() },
        TimelineTally { entries: 4, leads: 1, dead_ends: 0 },
    );
    let fresh =
        usage(meta("Fresh", Difficulty::Hard, Os::Linux, None, None), vec![], vec![], LootTally::default(), TimelineTally::default());
    let techs = [technique("SMB relay", &["Blue", "Lame"]), technique("SUID", &["Lame"]), technique("Unused", &[])];
    summarize(vec![lame, blue, fresh], vec![("Broken".into(), "box.md: bad".into())], &techs)
}

#[test]
fn counts_and_breakdowns_keep_a_fixed_order() {
    let s = sample();
    assert_eq!((s.boxes.len(), s.user_owned, s.root_owned, s.retired), (3, 2, 1, 0));
    assert_eq!(s.broken, [("Broken".to_string(), "box.md: bad".to_string())]);
    let pairs = |v: &[Count]| v.iter().map(|c| (c.label.clone(), c.count)).collect::<Vec<_>>();
    // Every choice, in enum order, zeros included.
    assert_eq!(
        pairs(&s.by_difficulty),
        [("easy", 2), ("medium", 0), ("hard", 1), ("insane", 0), ("unknown", 0)].map(|(l, c)| (l.to_string(), c))
    );
    assert_eq!(pairs(&s.by_os), [("linux", 2), ("windows", 1), ("other", 0)].map(|(l, c)| (l.to_string(), c)));
    assert_eq!(s.by_phase.iter().map(|c| c.count).sum::<usize>(), 3);
}

#[test]
fn owned_times_take_the_median_and_the_fastest() {
    let s = sample();
    // User: Blue 1h, Lame 2h. Root: Lame 3h 30m.
    assert_eq!(s.time_to_user, TimeStats { owned: 2, median: Some("2h 0m".into()), fastest: Some("1h 0m".into()) });
    assert_eq!(s.time_to_root, TimeStats { owned: 1, median: Some("3h 30m".into()), fastest: Some("3h 30m".into()) });
    let lame = s.boxes.iter().find(|b| b.meta.name == "Lame").unwrap();
    assert_eq!((lame.time_to_user.as_deref(), lame.time_to_root.as_deref()), (Some("2h 0m"), Some("3h 30m")));
    let none = summarize(vec![], vec![], &[]);
    assert_eq!(none.time_to_user, TimeStats { owned: 0, median: None, fastest: None });
}

#[test]
fn playbooks_steps_services_techniques_and_totals_roll_up() {
    let s = sample();
    let pbs: Vec<_> = s.playbooks.iter().map(|p| (p.id.as_str(), p.boxes, p.done, p.found)).collect();
    assert_eq!(pbs, [("recon", 2, 5, 2), ("smb", 1, 1, 1)]);
    let steps: Vec<_> = s.productive_steps.iter().map(|p| (p.playbook.as_str(), p.ask.as_str(), p.found)).collect();
    assert_eq!(steps, [("RECON", "Which ports?", 2), ("SMB", "Anonymous shares?", 1)]);
    let services: Vec<_> = s.services.iter().map(|c| (c.label.as_str(), c.count)).collect();
    assert_eq!(services[0], ("microsoft-ds", 2));
    assert!(services.contains(&("msrpc", 1)), "one per box: {services:?}");
    assert_eq!(s.techniques.iter().map(|t| (t.title.as_str(), t.boxes)).collect::<Vec<_>>(), [("SMB relay", 2), ("SUID", 1)]);
    assert_eq!(s.unused_techniques.iter().map(|t| t.title.as_str()).collect::<Vec<_>>(), ["Unused"]);
    assert_eq!(s.loot, LootTotals { credentials: 1, users: 2, hashes: 2, cracked: 1, user_flags: 2, root_flags: 1 });
    assert_eq!(s.timeline, TimelineTally { entries: 14, leads: 4, dead_ends: 2 });
}

#[test]
fn long_lists_are_capped() {
    let many: Vec<ServiceSummary> = (0..40).map(|i| service(1000 + i, &format!("svc{i:02}"))).collect();
    let u = usage(meta("Big", Difficulty::Easy, Os::Linux, None, None), vec![], many, LootTally::default(), TimelineTally::default());
    assert_eq!(summarize(vec![u], vec![], &[]).services.len(), TOP_SERVICES);
}

#[test]
fn independence_rolls_up_per_box_oldest_first() {
    let hinted = |id: &str, cold, hinted, hints| PlaybookUsage { cold, hinted, hints, ..pb(id, cold + hinted, &[]) };
    let at = |name: &str, created: Option<&str>, playbooks| {
        let mut m = meta(name, Difficulty::Easy, Os::Linux, None, None);
        m.created = created.map(Into::into);
        usage(m, playbooks, vec![], LootTally::default(), TimelineTally::default())
    };
    let s = summarize(
        vec![
            // 04:00 UTC, so later than "Early" (01:00 UTC), though it sorts first as text.
            at("Late", Some("2026-11-01T23:00:00-05:00"), vec![hinted("web", 3, 1, 1)]),
            at("Early", Some("2026-11-02T01:00:00+00:00"), vec![hinted("web", 1, 2, 5), hinted("ftp", 0, 1, 2)]),
            at("Undated", None, vec![hinted("web", 2, 0, 0)]),
            // Steps marked but no ladder used: not part of the metric.
            at("Plain", Some("2026-10-01T00:00:00+00:00"), vec![pb("recon", 4, &[])]),
        ],
        vec![],
        &[],
    );
    let i = &s.independence;
    let rows: Vec<_> = i.boxes.iter().map(|b| (b.name.as_str(), b.cold, b.hinted, b.hints)).collect();
    assert_eq!(rows, [("Early", 1, 3, 7), ("Late", 3, 1, 1), ("Undated", 2, 0, 0)]);
    assert_eq!((i.cold, i.hinted, i.hints), (6, 4, 8));
    assert_eq!(summarize(vec![], vec![], &[]).independence, Independence::default());
}
