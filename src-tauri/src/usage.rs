//! What one box used and found, for the tree's info panel (and the summary
//! later): the techniques its notes link to, the playbooks it worked through,
//! its services, loot counts (never values) and timeline counts. Not here:
//! how any of those are stored; each comes from its own module.

use serde::Serialize;

use crate::boxes::{self, BoxMeta, TimelineTally};
use crate::error::{AppError, Result};
use crate::index::TechniqueUsage;
use crate::loot::{self, LootTally};
use crate::playbook::{self, PlaybookUsage};
use crate::services::ServiceSummary;
use crate::vault::Vault;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TechniqueRef {
    pub path: String,
    pub title: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BoxUsage {
    pub meta: BoxMeta,
    pub techniques: Vec<TechniqueRef>,
    pub playbooks: Vec<PlaybookUsage>,
    pub services: Vec<ServiceSummary>,
    pub loot: LootTally,
    pub timeline: TimelineTally,
}

/// `techniques` is the index's technique usage (which boxes link to what).
pub fn box_usage(vault: &Vault, techniques: &[TechniqueUsage], name: &str) -> Result<BoxUsage> {
    let bx = boxes::get(vault, name)?;
    let name = bx.meta.name.as_str();
    let techniques = techniques
        .iter()
        .filter(|t| t.boxes.iter().any(|b| b == name))
        .map(|t| TechniqueRef { path: t.path.clone(), title: t.title.clone() })
        .collect();
    let state_notes: Vec<String> = std::iter::once(bx.notes.clone()).chain(bx.services.iter().map(|s| s.path.clone())).collect();
    let playbooks = playbook::usage(vault, &state_notes);
    let loot = loot::tally(vault, name)?;
    let timeline = match vault.read_note(&bx.timeline) {
        Ok(doc) => boxes::tally_timeline(&doc),
        Err(AppError::NotFound(_)) => TimelineTally::default(),
        Err(e) => return Err(e),
    };
    Ok(BoxUsage { meta: bx.meta, techniques, playbooks, services: bx.services, loot, timeline })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boxes::{LogKind, NewBox};
    use crate::index::Index;
    use crate::loot::{HashEntry, Loot};
    use crate::playbook::StepState;

    const PLAYBOOK: &str = "---\ntype: playbook\nid: recon\nphases: [recon]\n---\n# Recon\n\n## Which ports are open?\nwhy: x\n\n## Which versions?\nwhy: y\n\n## Any UDP?\nwhy: z\n";

    fn setup() -> (tempfile::TempDir, Vault) {
        let d = tempfile::tempdir().unwrap();
        let v = Vault::open(d.path()).unwrap();
        for f in ["playbooks", "techniques"] {
            v.create_folder("", f).unwrap();
        }
        v.create_file("playbooks/recon.md", PLAYBOOK).unwrap();
        v.create_file("techniques/Kerberoasting.md", "# Kerberoasting\n").unwrap();
        v.create_file("techniques/SUID abuse.md", "# SUID abuse\n").unwrap();
        for n in ["Lame", "Blue"] {
            let input: NewBox =
                serde_json::from_value(serde_json::json!({ "name": n, "os": "linux", "difficulty": "easy", "profile": "parrot" })).unwrap();
            boxes::create(&v, input).unwrap();
        }
        (d, v)
    }

    #[test]
    fn collects_what_a_box_used() {
        let (_d, v) = setup();
        // Techniques: linked from Lame's notes (one link only from Blue).
        let notes = v.read_note("boxes/Lame/box.md").unwrap();
        v.write_note("boxes/Lame/box.md", &format!("{notes}\nUsed [[Kerberoasting]].\n")).unwrap();
        v.write_note("boxes/Blue/loot.md", "# l\n").unwrap();
        let blue = v.read_note("boxes/Blue/box.md").unwrap();
        v.write_note("boxes/Blue/box.md", &format!("{blue}\n[[SUID abuse]]\n")).unwrap();
        // Playbook steps: two marked on Lame's box.md.
        let (pbs, _) = crate::playbook::load_all(&v);
        let keys: Vec<String> = pbs[0].steps.iter().map(|s| format!("{}_{}", pbs[0].id, s.id)).collect();
        crate::playbook::set_step_state(&v, "boxes/Lame/box.md", &keys[0], StepState::Done).unwrap();
        crate::playbook::set_step_state(&v, "boxes/Lame/box.md", &keys[1], StepState::Found).unwrap();
        // Loot and timeline.
        let loot = Loot {
            users: vec!["root".into(), "makis".into()],
            hashes: vec![HashEntry { user: "root".into(), hash: "abc".into(), kind: "md5".into(), cracked: "pw".into() }],
            user_flag: "0123456789abcdef0123456789abcdef".into(),
            ..Loot::default()
        };
        crate::loot::save(&v, "Lame", &loot).unwrap();
        boxes::log(&v, "Lame", LogKind::Lead, "Samba 3.0.20").unwrap();
        boxes::log(&v, "Lame", LogKind::DeadEnd, "distcc").unwrap();

        let mut idx = Index::open(&v).unwrap();
        idx.sync(&v).unwrap();
        let u = box_usage(&v, &idx.technique_usage().unwrap(), "Lame").unwrap();

        assert_eq!(u.meta.name, "Lame");
        assert_eq!(u.techniques.iter().map(|t| t.title.as_str()).collect::<Vec<_>>(), ["Kerberoasting"]);
        assert_eq!(u.playbooks.len(), 1);
        let p = &u.playbooks[0];
        assert_eq!((p.id.as_str(), p.steps, p.done, p.found, p.skipped), ("recon", 3, 1, 1, 0));
        assert_eq!(u.loot, LootTally { credentials: 0, users: 2, hashes: 1, cracked: 1, user_flag: true, root_flag: false });
        // created + user-owned milestone (from the flag) + lead + dead end.
        assert_eq!((u.timeline.leads, u.timeline.dead_ends), (1, 1));
        assert!(u.timeline.entries >= 3, "{:?}", u.timeline);

        // No loot value crosses the API, only counts.
        let json = serde_json::to_string(&u).unwrap();
        // The message names the value by position only, so a failure never prints it.
        for (i, value) in ["0123456789abcdef", "makis", "abc\"", "\"pw\""].iter().enumerate() {
            assert!(!json.contains(value), "loot value #{i} leaked into the usage JSON");
        }

        // Blue has nothing marked: no playbooks, its own technique only.
        let b = box_usage(&v, &idx.technique_usage().unwrap(), "Blue").unwrap();
        assert!(b.playbooks.is_empty());
        assert_eq!(b.techniques.iter().map(|t| t.title.as_str()).collect::<Vec<_>>(), ["SUID abuse"]);
    }

    #[test]
    fn refuses_bad_names_and_missing_boxes() {
        let (_d, v) = setup();
        for bad in ["", "../x", "Nope", ".trash"] {
            assert!(box_usage(&v, &[], bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn timeline_tally_counts_only_entry_headings() {
        let doc = "# Lame · Timeline\n\n### 2026-11-14 10:00 · recon · created\n\nBox created.\n\n\
                   ### 2026-11-14 10:05 · enum · finding\n\n### not an entry\n\n\
                   ### 2026-11-14 10:06 · nophase · finding\n\n### 2026-11-14 10:07 · foothold · dead end\n\n\
                   ### 2026-11-14 10:08 · foothold · lead\n";
        // "finding" is what leads were called before; both count.
        assert_eq!(boxes::tally_timeline(doc), TimelineTally { entries: 4, leads: 2, dead_ends: 1 });
    }
}
