//! Drill tests: the interval rule, the built-in deck's content rule, which
//! technique notes become cards, sessions and the schedule file.

use super::schedule::{next_interval, SCHEDULE_PATH};
use super::*;

const TODAY: &str = "2026-11-29";

fn vault() -> (tempfile::TempDir, Vault) {
    let dir = tempfile::tempdir().unwrap();
    let v = Vault::open(dir.path()).unwrap();
    v.create_folder("", "techniques").unwrap();
    (dir, v)
}

#[test]
fn intervals_grow_with_good_recall_and_reset_on_again() {
    use Grade::*;
    let walk = |grades: &[Grade]| grades.iter().fold(0, |n, g| next_interval(n, *g));
    assert_eq!([Again, Hard, Good, Easy].map(|g| next_interval(0, g)), [0, 1, 1, 4]);
    assert_eq!(walk(&[Good, Good, Good, Good]), 8);
    assert_eq!(walk(&[Easy, Easy]), 12);
    assert_eq!(walk(&[Good, Good, Good, Again]), 0);
    assert_eq!(walk(&[Good, Hard]), 1, "hard keeps the gap");
    assert_eq!(walk(&[Easy; 10]), 180, "capped");
}

#[test]
fn port_cards_are_nudges_with_real_controls() {
    let cards = port_cards();
    let mut ids: Vec<&str> = cards.iter().map(|c| c.id.as_str()).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), cards.len(), "unique ids");
    for p in ports::PORTS {
        // The same rule as starter hints: tool names at most, never commands.
        for bad in ["`", "{{", " -", "$(", "|"] {
            assert!(!p.first_move.contains(bad), "{}: {bad:?} in {:?}", p.port, p.first_move);
        }
        assert!(["AC-3", "AC-6", "AC-14", "AC-17", "CM-6", "CM-7", "IA-2", "IA-5", "SC-8", "SI-10"].contains(&p.control.0));
        assert!(["tcp", "udp"].contains(&p.proto));
    }
}

#[test]
fn only_written_technique_notes_are_cards() {
    let (_d, v) = vault();
    v.create_file("techniques/Empty.md", "# Empty\n\n## What it is\n\n## When to use it\n\n## How I used it\n").unwrap();
    v.create_file(
        "techniques/Kerberoasting.md",
        "# Kerberoasting\n\n## What it is\n\nRequesting service tickets and cracking them offline.\n\n```\n## not a heading\n```\n\n## When to use it\n\nYou have any domain user.\n\n## How I used it\n\nSecret box details.\n",
    )
    .unwrap();
    let (cards, unwritten) = technique_cards(&v);
    assert_eq!(unwritten, 1);
    assert_eq!(cards.len(), 1);
    let c = &cards[0];
    assert_eq!(
        (c.id.as_str(), c.front.as_str(), c.path.as_deref()),
        ("technique-kerberoasting", "Kerberoasting", Some("techniques/Kerberoasting.md"))
    );
    assert_eq!(c.back[0].text, "Requesting service tickets and cracking them offline.\n\n```\n## not a heading\n```");
    assert_eq!(c.back[1].text, "You have any domain user.");
    assert!(c.back.iter().all(|f| !f.text.contains("Secret")), "only the two recall sections");
}

#[test]
fn sessions_show_due_then_a_few_new_cards() {
    let (_d, v) = vault();
    let first = session(&v, DECK_PORTS, TODAY).unwrap();
    assert_eq!(first.len(), NEW_PER_SESSION, "a new deck arrives a few cards at a time");
    assert!(first.iter().all(|c| c.new));

    // Good: back in a day. Again: still due today, now first in line.
    assert_eq!(grade(&v, &first[0].id, Grade::Good, TODAY).unwrap().due, "2026-11-30");
    assert_eq!(grade(&v, &first[1].id, Grade::Again, TODAY).unwrap().due, TODAY);
    let next = session(&v, DECK_PORTS, TODAY).unwrap();
    assert_eq!(next[0].id, first[1].id);
    assert!(!next[0].new);
    assert!(next.iter().all(|c| c.id != first[0].id), "not due until tomorrow");

    let o = overview(&v, TODAY);
    let ports = &o.decks[0];
    assert_eq!((ports.total, ports.due, ports.new), (ports::PORTS.len(), 1, ports::PORTS.len() - 2));
    assert_eq!(ports.session, session(&v, DECK_PORTS, TODAY).unwrap().len(), "the overview says how many a session shows");
    // Tomorrow both are due, longest overdue first.
    let tomorrow = session(&v, DECK_PORTS, "2026-11-30").unwrap();
    assert_eq!([&tomorrow[0].id, &tomorrow[1].id], [&first[1].id, &first[0].id]);
}

#[test]
fn the_schedule_is_plain_markdown_and_only_holds_real_cards() {
    let (_d, v) = vault();
    assert!(grade(&v, "port-1-tcp", Grade::Good, TODAY).is_err(), "not a card");
    assert!(grade(&v, "../x", Grade::Good, TODAY).is_err());
    assert!(!v.file_exists(SCHEDULE_PATH), "nothing written for a refused grade");

    grade(&v, "port-445-tcp", Grade::Easy, TODAY).unwrap();
    let doc = v.read_note(SCHEDULE_PATH).unwrap();
    assert!(
        doc.starts_with("---\ntype: drills\ncards:\n  port-445-tcp: \"2026-12-03 4\"\ndays: [2026-11-29]\n---\n# Drill schedule\n"),
        "{doc}"
    );

    // Your own notes in the file are kept; a broken entry just makes that card new.
    let edited = doc.replace("2026-12-03 4", "soon") + "\nMy own note.\n";
    v.write_note(SCHEDULE_PATH, &edited).unwrap();
    assert_eq!(overview(&v, TODAY).decks[0].new, ports::PORTS.len());
    assert_eq!(grade(&v, "port-445-tcp", Grade::Good, TODAY).unwrap().interval, 1, "starts over");
    let doc = v.read_note(SCHEDULE_PATH).unwrap();
    assert!(doc.ends_with("My own note.\n") && doc.contains("port-445-tcp: \"2026-11-30 1\""), "{doc}");
}

#[test]
fn the_streak_counts_days_in_a_row() {
    use super::schedule::streak;
    let days = |d: &[&str]| d.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    assert_eq!(streak(&days(&[]), TODAY), (0, false));
    assert_eq!(streak(&days(&["2026-11-27", "2026-11-28", "2026-11-29"]), TODAY), (3, true));
    // Not drilled yet today: yesterday's streak still stands.
    assert_eq!(streak(&days(&["2026-11-27", "2026-11-28"]), TODAY), (2, false));
    // A missed day breaks it.
    assert_eq!(streak(&days(&["2026-11-26", "2026-11-28", "2026-11-29"]), TODAY), (2, true));
    assert_eq!(streak(&days(&["2026-11-27"]), TODAY), (0, false));
    // Across a month end.
    assert_eq!(streak(&days(&["2026-11-30", "2026-12-01"]), "2026-12-01"), (2, true));

    // Grading records the day once, and the overview reports it.
    let (_d, v) = vault();
    grade(&v, "port-445-tcp", Grade::Good, "2026-11-28").unwrap();
    grade(&v, "port-21-tcp", Grade::Good, TODAY).unwrap();
    grade(&v, "port-22-tcp", Grade::Good, TODAY).unwrap();
    assert_eq!(super::schedule::days(&v), ["2026-11-28", TODAY]);
    let o = overview(&v, TODAY);
    assert_eq!((o.streak, o.drilled_today), (2, true));
    assert_eq!(overview(&v, "2026-12-01").streak, 0, "a missed day ends it");
}
