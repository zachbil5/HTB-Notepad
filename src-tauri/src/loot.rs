//! Structured loot stored as plain markdown in `boxes/<Name>/loot.md`:
//!
//! ```markdown
//! ## Credentials
//! | Service | Username | Password / Hash | Source |
//! |---|---|---|---|
//! | ssh | bob | hunter2 | config.php |
//!
//! ## Users
//! - bob
//!
//! ## Hashes
//! | User | Hash | Type | Cracked |
//! |---|---|---|---|
//!
//! ## Flags
//! - user: ...
//! - root: ...
//! ```
//!
//! Only these blocks are rewritten; any other text in the file is kept.
//! loot.md is git-ignored by the vault's .gitignore and never copied into
//! the timeline.

use serde::{Deserialize, Serialize};

use crate::boxes::{self, sanitize, BoxPatch};
use crate::error::{AppError, Result};
use crate::validate;
use crate::vault::is_deceptive;

const MAX_ROWS: usize = 1000;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Credential {
    pub service: String,
    pub username: String,
    pub secret: String,
    pub source: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HashEntry {
    pub user: String,
    pub hash: String,
    pub kind: String,
    pub cracked: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Loot {
    pub credentials: Vec<Credential>,
    pub users: Vec<String>,
    pub hashes: Vec<HashEntry>,
    pub user_flag: String,
    pub root_flag: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LootView {
    pub loot: Loot,
    pub path: String,
    /// Milestones that were ticked automatically because a flag was added.
    pub owned: Vec<String>,
}

/// One table cell / list item: no control or invisible characters, single
/// line, length-capped.
fn clean(s: &str, max: usize) -> String {
    let s = sanitize(s);
    let s: String = s.chars().filter(|c| !is_deceptive(*c)).map(|c| if c == '\n' || c == '\t' { ' ' } else { c }).collect();
    s.trim().chars().take(max).collect()
}

fn flag(s: &str) -> Result<String> {
    let f = clean(s, 128);
    let ok = f.chars().all(|c| c.is_ascii_alphanumeric() || "{}_-!.@$#".contains(c));
    if ok { Ok(f) } else { Err(AppError::Rejected("flag contains unexpected characters".into())) }
}

fn escape_cell(s: &str) -> String {
    s.replace('|', "\\|")
}

fn split_row(line: &str) -> Vec<String> {
    let inner = line.trim().trim_start_matches('|');
    let inner = inner.strip_suffix('|').filter(|r| !r.ends_with('\\')).unwrap_or(inner);
    let mut cells = Vec::new();
    let mut cur = String::new();
    let mut chars = inner.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&'|') => {
                cur.push('|');
                chars.next();
            }
            '|' => cells.push(std::mem::take(&mut cur).trim().to_string()),
            c => cur.push(c),
        }
    }
    cells.push(cur.trim().to_string());
    cells
}

fn is_separator(cells: &[String]) -> bool {
    cells.iter().all(|c| !c.is_empty() && c.chars().all(|ch| ch == '-' || ch == ':'))
}

/// (heading line index, end line index exclusive) of a `## Name` section.
fn section(lines: &[String], name: &str) -> Option<(usize, usize)> {
    let start = lines.iter().position(|l| {
        l.trim().strip_prefix("## ").is_some_and(|h| h.trim().eq_ignore_ascii_case(name))
    })?;
    let end = lines[start + 1..]
        .iter()
        .position(|l| l.starts_with("## ") || l.starts_with("# "))
        .map_or(lines.len(), |i| start + 1 + i);
    Some((start, end))
}

fn table_rows(lines: &[String], name: &str) -> Vec<Vec<String>> {
    let Some((s, e)) = section(lines, name) else { return Vec::new() };
    lines[s + 1..e]
        .iter()
        .filter(|l| l.trim_start().starts_with('|'))
        .map(|l| split_row(l))
        .skip(1) // header row
        .filter(|cells| !is_separator(cells))
        .take(MAX_ROWS)
        .collect()
}

fn list_items(lines: &[String], name: &str) -> Vec<String> {
    let Some((s, e)) = section(lines, name) else { return Vec::new() };
    lines[s + 1..e]
        .iter()
        .filter_map(|l| l.trim_start().strip_prefix("- ").or_else(|| l.trim_start().strip_prefix("* ")))
        .map(|i| i.trim().to_string())
        .filter(|i| !i.is_empty())
        .take(MAX_ROWS)
        .collect()
}

fn flag_value(lines: &[String], which: &str) -> String {
    let Some((s, e)) = section(lines, "Flags") else { return String::new() };
    lines[s + 1..e]
        .iter()
        .find_map(|l| {
            let t = l.trim_start().strip_prefix("- ")?;
            let (k, v) = t.split_once(':')?;
            k.trim().eq_ignore_ascii_case(which).then(|| v.trim().trim_matches('`').to_string())
        })
        .unwrap_or_default()
}

pub fn parse(doc: &str) -> Loot {
    let lines: Vec<String> = doc.lines().map(str::to_string).collect();
    let cell = |row: &[String], i: usize| row.get(i).cloned().unwrap_or_default();
    Loot {
        credentials: table_rows(&lines, "Credentials")
            .iter()
            .map(|r| Credential { service: cell(r, 0), username: cell(r, 1), secret: cell(r, 2), source: cell(r, 3) })
            .filter(|c| !(c.service.is_empty() && c.username.is_empty() && c.secret.is_empty()))
            .collect(),
        users: list_items(&lines, "Users"),
        hashes: table_rows(&lines, "Hashes")
            .iter()
            .map(|r| HashEntry { user: cell(r, 0), hash: cell(r, 1), kind: cell(r, 2), cracked: cell(r, 3) })
            .filter(|h| !h.hash.is_empty())
            .collect(),
        user_flag: flag_value(&lines, "user"),
        root_flag: flag_value(&lines, "root"),
    }
}

/// Replace the lines in a section that match `owned` with `block` (placed
/// where the first matching line was), creating the section if needed.
fn replace_block(lines: &mut Vec<String>, name: &str, owned: impl Fn(&str) -> bool, block: Vec<String>) {
    let Some((s, e)) = section(lines, name) else {
        if lines.last().is_some_and(|l| !l.trim().is_empty()) {
            lines.push(String::new());
        }
        lines.push(format!("## {name}"));
        lines.push(String::new());
        lines.extend(block);
        return;
    };
    let first = (s + 1..e).find(|&i| owned(&lines[i]));
    let kept: Vec<String> = lines[s + 1..e].iter().filter(|l| !owned(l)).cloned().collect();
    let insert_at = match first {
        Some(i) => lines[s + 1..i].iter().filter(|l| !owned(l)).count(),
        None => kept.iter().position(|l| !l.trim().is_empty()).unwrap_or(kept.len()).min(1),
    };
    let mut body = kept;
    let at = insert_at.min(body.len());
    body.splice(at..at, block);
    // Keep a blank line before the next heading.
    if e < lines.len() && body.last().is_some_and(|l| !l.trim().is_empty()) {
        body.push(String::new());
    }
    lines.splice(s + 1..e, body);
}

fn table(header: &[&str], rows: Vec<Vec<String>>) -> Vec<String> {
    let mut out = vec![format!("| {} |", header.join(" | ")), format!("|{}", "---|".repeat(header.len()))];
    out.extend(rows.into_iter().map(|r| format!("| {} |", r.iter().map(|c| escape_cell(c)).collect::<Vec<_>>().join(" | "))));
    out
}

pub fn render(doc: &str, loot: &Loot) -> String {
    let mut lines: Vec<String> = doc.lines().map(str::to_string).collect();
    let is_table = |l: &str| l.trim_start().starts_with('|');
    let is_item = |l: &str| l.trim_start().starts_with("- ") || l.trim_start().starts_with("* ");
    let is_flag = |l: &str| {
        let t = l.trim_start();
        ["- user:", "- root:"].iter().any(|p| t.to_ascii_lowercase().starts_with(p))
    };

    let creds = loot.credentials.iter().map(|c| vec![c.service.clone(), c.username.clone(), c.secret.clone(), c.source.clone()]).collect();
    replace_block(&mut lines, "Credentials", is_table, table(&["Service", "Username", "Password / Hash", "Source"], creds));
    replace_block(&mut lines, "Users", is_item, loot.users.iter().map(|u| format!("- {u}")).collect());
    let hashes = loot.hashes.iter().map(|h| vec![h.user.clone(), h.hash.clone(), h.kind.clone(), h.cracked.clone()]).collect();
    replace_block(&mut lines, "Hashes", is_table, table(&["User", "Hash", "Type", "Cracked"], hashes));
    let flag_line = |k: &str, v: &str| if v.is_empty() { format!("- {k}:") } else { format!("- {k}: {v}") };
    replace_block(&mut lines, "Flags", is_flag, vec![flag_line("user", &loot.user_flag), flag_line("root", &loot.root_flag)]);

    let mut out = lines.join("\n");
    out.push('\n');
    out
}

fn validated(loot: &Loot) -> Result<Loot> {
    if loot.credentials.len() > MAX_ROWS || loot.users.len() > MAX_ROWS || loot.hashes.len() > MAX_ROWS {
        return Err(AppError::Rejected(format!("at most {MAX_ROWS} entries per section")));
    }
    let mut users: Vec<String> = Vec::new();
    for u in &loot.users {
        let u = clean(u, 200);
        if !u.is_empty() && !users.contains(&u) {
            users.push(u);
        }
    }
    Ok(Loot {
        credentials: loot
            .credentials
            .iter()
            .map(|c| Credential {
                service: clean(&c.service, 100),
                username: clean(&c.username, 200),
                secret: clean(&c.secret, 2000),
                source: clean(&c.source, 200),
            })
            .filter(|c| !(c.service.is_empty() && c.username.is_empty() && c.secret.is_empty()))
            .collect(),
        users,
        hashes: loot
            .hashes
            .iter()
            .map(|h| HashEntry {
                user: clean(&h.user, 200),
                hash: clean(&h.hash, 4000),
                kind: clean(&h.kind, 60),
                cracked: clean(&h.cracked, 2000),
            })
            .filter(|h| !h.hash.is_empty())
            .collect(),
        user_flag: flag(&loot.user_flag)?,
        root_flag: flag(&loot.root_flag)?,
    })
}

fn loot_path(name: &str) -> Result<String> {
    Ok(format!("boxes/{}/loot.md", validate::box_name(name)?))
}

pub fn get(vault: &crate::vault::Vault, name: &str) -> Result<LootView> {
    let path = loot_path(name)?;
    let doc = match vault.read_note(&path) {
        Ok(d) => d,
        Err(AppError::NotFound(_)) => String::new(),
        Err(e) => return Err(e),
    };
    Ok(LootView { loot: parse(&doc), path, owned: Vec::new() })
}

/// Save loot. Adding a user or root flag also ticks that milestone on the
/// box (the flag value itself is never written to the timeline).
pub fn save(vault: &crate::vault::Vault, name: &str, loot: &Loot) -> Result<LootView> {
    let path = loot_path(name)?;
    let bx = boxes::get(vault, name)?;
    let loot = validated(loot)?;
    let doc = match vault.read_note(&path) {
        Ok(d) => d,
        Err(AppError::NotFound(_)) => format!("# {} · Loot\n", bx.meta.name),
        Err(e) => return Err(e),
    };
    let out = render(&doc, &loot);
    if vault.read_note(&path).is_ok() {
        vault.write_note(&path, &out)?;
    } else {
        vault.create_file(&path, &out)?;
    }

    let mut owned = Vec::new();
    let patch = BoxPatch {
        user_owned: (!loot.user_flag.is_empty() && bx.meta.user_owned.is_none()).then_some(true),
        root_owned: (!loot.root_flag.is_empty() && bx.meta.root_owned.is_none()).then_some(true),
        ..Default::default()
    };
    if patch.user_owned.is_some() {
        owned.push("user".to_string());
    }
    if patch.root_owned.is_some() {
        owned.push("root".to_string());
    }
    if !owned.is_empty() {
        boxes::update(vault, &bx.meta.name, patch)?;
    }
    Ok(LootView { loot: parse(&out), path, owned })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boxes::{Difficulty, NewBox, Os, Profile};
    use crate::vault::Vault;
    use std::collections::BTreeMap;

    const TEMPLATE: &str = include_str!("../resources/loot.md");

    #[test]
    fn template_parses_empty_and_roundtrips() {
        let doc = TEMPLATE.replace("{{NAME}}", "Lame");
        assert_eq!(parse(&doc), Loot::default());
        let loot = Loot {
            credentials: vec![Credential { service: "ssh".into(), username: "bob".into(), secret: "pa|ss word".into(), source: "config.php".into() }],
            users: vec!["bob".into(), "alice".into()],
            hashes: vec![HashEntry { user: "root".into(), hash: "$6$abc$def".into(), kind: "sha512crypt".into(), cracked: String::new() }],
            user_flag: "0123456789abcdef0123456789abcdef".into(),
            root_flag: String::new(),
        };
        let out = render(&doc, &loot);
        assert_eq!(parse(&out), loot);
        // Untouched content survives, sections stay in place.
        assert!(out.contains("## Interesting Files"));
        assert!(out.contains("> Kept out of git"));
        assert!(out.contains("| ssh | bob | pa\\|ss word | config.php |"));
        let creds = out.find("## Credentials").unwrap();
        let users = out.find("## Users").unwrap();
        assert!(creds < users && out[creds..users].contains("| ssh |"));
        // Rendering twice is stable.
        assert_eq!(render(&out, &loot), out);
    }

    #[test]
    fn hand_written_text_in_sections_is_kept() {
        let doc = "# Loot\n\n## Users\n\nFound via SMB null session:\n- bob\n\nmore notes\n";
        let loot = Loot { users: vec!["bob".into(), "carol".into()], ..Default::default() };
        let out = render(doc, &loot);
        assert!(out.contains("Found via SMB null session:\n- bob\n- carol\n\nmore notes"), "{out}");
        assert!(out.contains("## Credentials") && out.contains("## Flags"));
    }

    #[test]
    fn save_cleans_values_and_marks_owned() {
        let dir = tempfile::tempdir().unwrap();
        let v = Vault::open(dir.path()).unwrap();
        boxes::create(
            &v,
            NewBox {
                name: "Lame".into(),
                ip: "10.10.10.3".into(),
                domain: String::new(),
                hosts: vec![],
                os: Os::Linux,
                difficulty: Difficulty::Easy,
                profile: Profile::Parrot,
                vars: BTreeMap::new(),
            },
        )
        .unwrap();
        let loot = Loot {
            credentials: vec![Credential { service: "ftp\u{1b}[31m".into(), username: "bob\nx".into(), secret: "s\u{202E}ecret".into(), source: String::new() }],
            user_flag: "0123456789abcdef0123456789abcdef".into(),
            ..Default::default()
        };
        let view = save(&v, "Lame", &loot).unwrap();
        assert_eq!(view.owned, ["user"]);
        assert_eq!(view.loot.credentials[0], Credential { service: "ftp".into(), username: "bob x".into(), secret: "secret".into(), source: String::new() });
        let b = boxes::get(&v, "Lame").unwrap();
        assert!(b.meta.user_owned.is_some());
        let tl = v.read_note(&b.timeline).unwrap();
        assert!(tl.contains("**User owned.**"));
        assert!(!tl.contains("0123456789abcdef"), "flag never copied to the timeline");

        let bad = Loot { root_flag: "x; rm -rf /".into(), ..Default::default() };
        assert!(save(&v, "Lame", &bad).is_err());
    }
}
