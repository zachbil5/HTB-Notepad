//! Writeup export: one markdown file per box, for sharing.
//!
//! - Only boxes marked **retired** can be exported (HTB's rules forbid
//!   publishing writeups for active machines).
//! - loot.md is never included, and every loot value (passwords, hashes,
//!   cracked values, flags) is redacted wherever else it appears.
//! - Secret-shaped text is redacted too, even if it isn't in the loot:
//!   private-key blocks, crypt/Kerberos/NetNTLM hashes and 32/40/64/128
//!   character hex strings (flags, MD5/NTLM, SHA-1/256/512).
//! - Lines that still look like `password: …` are listed as warnings.
//! - Frontmatter is dropped and [[wikilinks]] become plain text.
//!
//! Redaction itself is in `redact.rs`; this file builds the writeup.

mod redact;

use serde::{Deserialize, Serialize};

use crate::boxes;
use crate::clock;
use crate::error::{AppError, Result};
use crate::frontmatter;
use crate::loot;
use crate::markdown::{heading, CodeBlocks};
use crate::text::capitalize;
use crate::vault::Vault;

#[cfg(fuzzing)]
pub(crate) use redact::redact;
use redact::{redact_all, secret_warnings, MIN_WORD_SECRET_LEN};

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
    /// What was redacted: (kind, count), for the preview.
    pub kinds: Vec<(String, usize)>,
    /// Things worth checking by hand before publishing.
    pub warnings: Vec<String>,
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
    let mut code = CodeBlocks::default();
    let mut dropped_h1 = false;
    for line in body.lines() {
        let in_code = code.in_code(line); // every line, so fences are tracked
        match heading(line).filter(|_| !in_code) {
            Some((1, _)) if !dropped_h1 => dropped_h1 = true,
            Some((level, text)) => out.push(format!("{} {text}", "#".repeat((level + levels).min(6)))),
            None => out.push(line.to_string()),
        }
    }
    prune_empty_sections(&mut out);
    out.join("\n").trim().to_string()
}

/// Drop headings with nothing under them (unfilled template sections).
/// Bottom-up, so a parent whose only children were empty goes too.
fn prune_empty_sections(lines: &mut Vec<String>) {
    let mut code = CodeBlocks::default();
    let level: Vec<Option<usize>> =
        lines.iter().map(|line| if code.in_code(line) { None } else { heading(line).map(|(l, _)| l) }).collect();
    let mut level = level;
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
    let mut doc = format!(
        "# {} · writeup\n\n> {} · {} · retired · exported {}\n",
        m.name,
        capitalize(m.os.as_str()),
        capitalize(m.difficulty.as_str()),
        clock::today()
    );
    let mut section = |title: &str, text: String| {
        if !text.trim().is_empty() {
            doc.push_str(&format!("\n## {title}\n\n{text}\n"));
        }
    };
    section("Notes", body(vault, &bx.notes, 1));
    if opts.services {
        let parts: Vec<String> = boxes::list_services(vault, &m.name)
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
    let (text, r, too_short) = redact_all(&unlink(&doc), &secrets(vault, &m.name));
    let mut warnings = Vec::new();
    if too_short > 0 {
        warnings.push(format!(
            "{too_short} loot value{} shorter than {MIN_WORD_SECRET_LEN} characters and can't be redacted safely: check the text yourself",
            if too_short == 1 { " is" } else { "s are" }
        ));
    }
    warnings.extend(secret_warnings(&text));
    let file_name = format!("{}-writeup.md", m.name.replace(' ', "-"));
    Ok(ExportPreview { text, redactions: r.total(), kinds: r.kinds, warnings, file_name })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boxes::{BoxPatch, Difficulty, LogKind, NewBox, Os, Phase, Profile};
    use crate::loot::{Credential, Loot};
    use crate::services;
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
                credentials: vec![Credential {
                    service: "smb".into(),
                    username: "makis".into(),
                    secret: "S3cretPass!".into(),
                    source: String::new(),
                }],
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
    fn headings_inside_nested_fences_are_left_alone() {
        let dir = tempfile::tempdir().unwrap();
        let v = Vault::open(dir.path()).unwrap();
        let pasted = crate::markdown::fenced(
            "",
            "```
# root shell banner
```",
        );
        v.create_file(
            "n.md",
            &format!(
                "# N

## Shell

{pasted}
"
            ),
        )
        .unwrap();
        assert_eq!(
            body(&v, "n.md", 1),
            format!(
                "### Shell

{pasted}"
            )
        );
    }

    #[test]
    fn prunes_only_empty_sections() {
        let mut lines: Vec<String> =
            "## A\n\n## B\ntext\n## C\n### C1\n\n## D\n### D1\nbody\n```\n# code\n```\n## E\n".lines().map(str::to_string).collect();
        prune_empty_sections(&mut lines);
        assert_eq!(lines.join("\n"), "## B\ntext\n## D\n### D1\nbody\n```\n# code\n```");
    }
}
