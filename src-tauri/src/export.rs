//! Writeup export: one markdown file per box, for sharing.
//!
//! - Only boxes marked **retired** can be exported (HTB's rules forbid
//!   publishing writeups for active machines).
//! - loot.md is never included, and every loot value (passwords, hashes,
//!   cracked values, flags) is redacted wherever else it appears.
//! - Any 32-character hex string (the HTB flag format, also MD5/NTLM
//!   hashes) is redacted too.
//! - Frontmatter is dropped and [[wikilinks]] become plain text.

use chrono::Local;
use serde::{Deserialize, Serialize};

use crate::boxes;
use crate::error::{AppError, Result};
use crate::frontmatter;
use crate::loot;
use crate::services;
use crate::vault::Vault;

pub const REDACTED: &str = "[REDACTED]";
const MIN_SECRET_LEN: usize = 4;

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportOptions {
    pub services: bool,
    pub timeline: bool,
    pub retro: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportPreview {
    pub text: String,
    pub redactions: usize,
    pub file_name: String,
}

/// Note body without frontmatter or its first H1 (the section heading
/// replaces it), with headings pushed down `levels` levels (max ######).
fn body(vault: &Vault, path: &str, levels: usize) -> String {
    let Ok(doc) = vault.read_note(path) else { return String::new() };
    let body = match frontmatter::split(&doc) {
        Ok((_, b)) => b.to_string(),
        Err(_) => doc,
    };
    let mut out = Vec::new();
    let mut in_fence = false;
    let mut dropped_h1 = false;
    for line in body.lines() {
        let t = line.trim_start();
        if t.starts_with("```") || t.starts_with("~~~") {
            in_fence = !in_fence;
        }
        if !in_fence && !dropped_h1 && line.starts_with("# ") {
            dropped_h1 = true;
            continue;
        }
        if !in_fence && line.starts_with('#') {
            let hashes = line.chars().take_while(|c| *c == '#').count();
            if line[hashes..].starts_with(' ') {
                let new = (hashes + levels).min(6);
                out.push(format!("{}{}", "#".repeat(new), &line[hashes..]));
                continue;
            }
        }
        out.push(line.to_string());
    }
    prune_empty_sections(&mut out);
    out.join("\n").trim().to_string()
}

/// Drop headings with nothing under them (unfilled template sections).
/// Bottom-up, so a parent whose only children were empty goes too.
fn prune_empty_sections(lines: &mut Vec<String>) {
    let mut in_fence = false;
    let mut level: Vec<Option<usize>> = Vec::with_capacity(lines.len());
    for line in lines.iter() {
        let t = line.trim_start();
        if t.starts_with("```") || t.starts_with("~~~") {
            in_fence = !in_fence;
        }
        let hashes = line.chars().take_while(|c| *c == '#').count();
        let is_heading = !in_fence && (1..=6).contains(&hashes) && line[hashes..].starts_with(' ');
        level.push(is_heading.then_some(hashes));
    }
    for i in (0..lines.len()).rev() {
        let Some(l) = level[i] else { continue };
        let next = (i + 1..lines.len()).find(|&j| !lines[j].trim().is_empty());
        let empty = match next {
            None => true,
            Some(j) => level[j].is_some_and(|nl| nl <= l),
        };
        if empty {
            let end = next.unwrap_or(lines.len());
            lines.drain(i..end);
            level.drain(i..end);
        }
    }
}

/// `[[target|alias]]` → alias, `[[target#h]]` → target, `[[ ]]` → removed.
fn unlink(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("[[") {
        let after = &rest[start + 2..];
        let Some(end) = after.find("]]").filter(|e| !after[..*e].contains('\n')) else {
            out.push_str(&rest[..start + 2]);
            rest = after;
            continue;
        };
        out.push_str(&rest[..start]);
        let inner = &after[..end];
        let shown = match inner.split_once('|') {
            Some((_, alias)) => alias,
            None => inner.split('#').next().unwrap_or(""),
        };
        let shown = shown.trim().rsplit('/').next().unwrap_or("").trim_end_matches(".md");
        out.push_str(shown);
        rest = &after[end + 2..];
    }
    out.push_str(rest);
    out
}

/// Replace whole 32-char hex runs (flags, MD5/NTLM hashes).
fn redact_hex32(text: &str) -> (String, usize) {
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut count = 0;
    let mut i = 0;
    let mut last = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_hexdigit() && (i == 0 || !bytes[i - 1].is_ascii_alphanumeric()) {
            let run = bytes[i..].iter().take_while(|b| b.is_ascii_hexdigit()).count();
            let next = bytes.get(i + run);
            if run == 32 && !next.is_some_and(|b| b.is_ascii_alphanumeric()) {
                out.push_str(&text[last..i]);
                out.push_str(REDACTED);
                count += 1;
                i += run;
                last = i;
                continue;
            }
            i += run.max(1);
            continue;
        }
        i += 1;
    }
    out.push_str(&text[last..]);
    (out, count)
}

/// Remove every loot value from the text, longest first.
pub fn redact(text: &str, secrets: &[String]) -> (String, usize) {
    let mut secrets: Vec<&String> = secrets.iter().filter(|s| s.chars().count() >= MIN_SECRET_LEN).collect();
    secrets.sort_by_key(|s| std::cmp::Reverse(s.len()));
    secrets.dedup();
    let mut out = text.to_string();
    let mut count = 0;
    for s in secrets {
        let n = out.matches(s.as_str()).count();
        if n > 0 {
            count += n;
            out = out.replace(s.as_str(), REDACTED);
        }
    }
    let (out, hex) = redact_hex32(&out);
    (out, count + hex)
}

fn secrets(vault: &Vault, name: &str) -> Vec<String> {
    let Ok(view) = loot::get(vault, name) else { return Vec::new() };
    let l = view.loot;
    let mut out: Vec<String> = Vec::new();
    out.extend(l.credentials.into_iter().map(|c| c.secret));
    for h in l.hashes {
        out.push(h.hash);
        out.push(h.cracked);
    }
    out.push(l.user_flag);
    out.push(l.root_flag);
    out.retain(|s| !s.trim().is_empty());
    out
}

pub fn build(vault: &Vault, name: &str, opts: ExportOptions) -> Result<ExportPreview> {
    let bx = boxes::get(vault, name)?;
    let m = &bx.meta;
    if !m.retired {
        return Err(AppError::Rejected(format!(
            "{} isn't marked retired. HTB doesn't allow publishing writeups for active machines; mark the box retired once it is",
            m.name
        )));
    }
    let cap = |s: &str| {
        let mut c = s.chars();
        c.next().map(|f| f.to_uppercase().chain(c).collect::<String>()).unwrap_or_default()
    };
    let mut doc = format!(
        "# {} · writeup\n\n> {} · {} · retired · exported {}\n",
        m.name,
        cap(m.os.as_str()),
        cap(m.difficulty.as_str()),
        Local::now().format("%Y-%m-%d")
    );
    let mut section = |title: &str, text: String| {
        if !text.trim().is_empty() {
            doc.push_str(&format!("\n## {title}\n\n{text}\n"));
        }
    };
    section("Notes", body(vault, &bx.notes, 1));
    if opts.services {
        let parts: Vec<String> = services::list(vault, &m.name)
            .iter()
            .map(|s| {
                let b = body(vault, &s.path, 2);
                let text = if b.is_empty() { String::new() } else { format!("\n\n{b}") };
                format!("### {}/{} · {}{text}", s.port, s.proto, s.service)
            })
            .collect();
        section("Services", parts.join("\n\n"));
    }
    if opts.timeline {
        section("Timeline", body(vault, &bx.timeline, 1));
    }
    if opts.retro {
        if let Some(r) = &bx.retro {
            section("Retrospective", body(vault, r, 1));
        }
    }
    let (text, redactions) = redact(&unlink(&doc), &secrets(vault, &m.name));
    let file_name = format!("{}-writeup.md", m.name.replace(' ', "-"));
    Ok(ExportPreview { text, redactions, file_name })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boxes::{BoxPatch, Difficulty, LogKind, NewBox, Os, Phase, Profile};
    use crate::loot::{Credential, Loot};
    use std::collections::BTreeMap;

    const FLAG: &str = "0123456789abcdef0123456789abcdef";

    fn setup() -> (tempfile::TempDir, Vault) {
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
        services::import(&v, "Lame", "Nmap scan report for 10.10.10.3\n445/tcp open netbios-ssn Samba 3.0.20\n", "test").unwrap();
        loot::save(
            &v,
            "Lame",
            &Loot {
                credentials: vec![Credential { service: "smb".into(), username: "makis".into(), secret: "S3cretPass!".into(), source: String::new() }],
                user_flag: FLAG.into(),
                ..Default::default()
            },
        )
        .unwrap();
        let notes = v.read_note("boxes/Lame/box.md").unwrap()
            + "\nLogged in as makis with S3cretPass! and read user.txt: 0123456789abcdef0123456789abcdef. See [[SUID abuse|SUID]] and [[techniques/Kerberoasting]].\n```\n# not a heading\n```\n";
        v.write_note("boxes/Lame/box.md", &notes).unwrap();
        boxes::log(&v, "Lame", LogKind::Output, "NTLM aad3b435b51404eeaad3b435b51404ee for admin").unwrap();
        (dir, v)
    }

    #[test]
    fn refuses_active_boxes() {
        let (_d, v) = setup();
        let err = build(&v, "Lame", ExportOptions { services: true, timeline: true, retro: true }).unwrap_err().to_string();
        assert!(err.contains("retired"), "{err}");
    }

    #[test]
    fn exports_redacted_writeup() {
        let (_d, v) = setup();
        boxes::update(&v, "Lame", BoxPatch { retired: Some(true), phase: Some(Phase::Retro), ..Default::default() }).unwrap();
        let p = build(&v, "Lame", ExportOptions { services: true, timeline: true, retro: true }).unwrap();
        let t = &p.text;
        assert!(t.starts_with("# Lame · writeup\n\n> Linux · Easy · retired"));
        assert!(!t.contains("S3cretPass!"), "credential redacted");
        assert!(!t.contains(FLAG), "flag redacted");
        assert!(!t.contains("aad3b435b51404eeaad3b435b51404ee"), "32-hex hash redacted");
        assert!(p.redactions >= 3, "{}", p.redactions);
        assert!(t.contains("with [REDACTED] and read user.txt: [REDACTED]."));
        assert!(t.contains("See SUID and Kerberoasting."), "wikilinks flattened");
        assert!(!t.contains("---\ntype: box"), "frontmatter dropped");
        assert!(!t.contains("## Credentials") && !t.contains("Loot"), "loot.md not included");
        assert!(t.contains("## Services\n\n### 445/tcp · netbios-ssn"));
        assert!(t.contains("### Lessons Learned\n"), "note headings demoted: {t}");
        assert!(!t.contains("### Recon"), "empty template sections dropped: {t}");
        assert!(t.contains("```\n# not a heading\n```"), "code untouched");
        assert!(t.contains("## Retrospective"));
        assert!(t.contains("## Timeline"));
        assert_eq!(p.file_name, "Lame-writeup.md");

        let lean = build(&v, "Lame", ExportOptions { services: false, timeline: false, retro: false }).unwrap();
        assert!(!lean.text.contains("## Services") && !lean.text.contains("## Timeline") && !lean.text.contains("## Retrospective"));
    }

    #[test]
    fn prunes_only_empty_sections() {
        let mut lines: Vec<String> = "## A\n\n## B\ntext\n## C\n### C1\n\n## D\n### D1\nbody\n```\n# code\n```\n## E\n"
            .lines()
            .map(str::to_string)
            .collect();
        prune_empty_sections(&mut lines);
        assert_eq!(lines.join("\n"), "## B\ntext\n## D\n### D1\nbody\n```\n# code\n```");
    }

    #[test]
    fn hex_redaction_is_exact() {
        let (out, n) = redact_hex32("a 0123456789abcdef0123456789abcdef b x0123456789abcdef0123456789abcdef 0123456789abcdef0123456789abcdef0 deadbeef");
        assert_eq!(n, 1);
        assert_eq!(out, "a [REDACTED] b x0123456789abcdef0123456789abcdef 0123456789abcdef0123456789abcdef0 deadbeef");
    }
}
