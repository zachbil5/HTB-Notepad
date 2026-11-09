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

use chrono::Local;
use serde::{Deserialize, Serialize};

use crate::boxes;
use crate::error::{AppError, Result};
use crate::frontmatter;
use crate::loot;
use crate::services;
use crate::vault::Vault;

pub const REDACTED: &str = "[REDACTED]";
/// Loot values this long are removed wherever they appear.
const MIN_SECRET_LEN: usize = 4;
/// Shorter loot values (down to this length) are removed as whole words only.
const MIN_WORD_SECRET_LEN: usize = 3;
const HEX_LENGTHS: &[usize] = &[32, 40, 64, 128];
const SECRET_WORDS: &[&str] = &["password", "passwd", "pwd", "pass", "secret", "token", "apikey", "api_key", "api-key"];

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

/// Running tally of the redaction passes.
#[derive(Default)]
struct Redacted {
    kinds: Vec<(String, usize)>,
}

impl Redacted {
    fn add(&mut self, kind: &str, n: usize) {
        if n == 0 {
            return;
        }
        match self.kinds.iter_mut().find(|(k, _)| k == kind) {
            Some((_, c)) => *c += n,
            None => self.kinds.push((kind.to_string(), n)),
        }
    }
    fn total(&self) -> usize {
        self.kinds.iter().map(|(_, n)| n).sum()
    }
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

fn word_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// Replace whole hex runs of the lengths in `HEX_LENGTHS` (an optional `0x`
/// prefix goes too): flags, MD5/NTLM, SHA-1/256/512.
fn redact_hex(text: &str) -> (String, usize) {
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut count = 0;
    let mut i = 0;
    let mut last = 0;
    while i < bytes.len() {
        if !bytes[i].is_ascii_hexdigit() {
            i += 1;
            continue;
        }
        let prefixed = i >= 2 && bytes[i - 1] == b'x' && bytes[i - 2] == b'0' && (i == 2 || !word_char(bytes[i - 3]));
        let starts_word = i == 0 || !word_char(bytes[i - 1]) || prefixed;
        let run = bytes[i..].iter().take_while(|b| b.is_ascii_hexdigit()).count();
        let ends_word = !bytes.get(i + run).is_some_and(|b| word_char(*b));
        if starts_word && ends_word && HEX_LENGTHS.contains(&run) {
            let from = if prefixed { i - 2 } else { i };
            out.push_str(&text[last..from]);
            out.push_str(REDACTED);
            count += 1;
            last = i + run;
        }
        i += run;
    }
    out.push_str(&text[last..]);
    (out, count)
}

/// Private-key blocks, from the `-----BEGIN … PRIVATE KEY-----` line to the
/// end of the matching END line. Public blocks (certificates) are kept.
fn redact_pem(text: &str) -> (String, usize) {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    let mut count = 0;
    while let Some(start) = rest.find("-----BEGIN ") {
        let header_end = rest[start..].find('\n').map_or(rest.len(), |e| start + e);
        let is_private = rest[start..header_end].contains("PRIVATE KEY");
        let end = rest[start..]
            .find("-----END ")
            .map(|e| rest[start + e..].find('\n').map_or(rest.len(), |l| start + e + l));
        match end {
            Some(end) if is_private => {
                out.push_str(&rest[..start]);
                out.push_str(REDACTED);
                count += 1;
                rest = &rest[end..];
            }
            _ => {
                out.push_str(&rest[..header_end]);
                rest = &rest[header_end..];
            }
        }
    }
    out.push_str(rest);
    (out, count)
}

/// `$6$…`, `$2y$…`, `$krb5tgs$…`-style hashes and NetNTLM responses
/// (`user::DOMAIN:challenge:…`), judged one whitespace-separated token at a time.
fn hash_kind(token: &str) -> Option<&'static str> {
    if token.len() >= 20 && token.starts_with('$') && token.matches('$').count() >= 3 {
        return Some("crypt/Kerberos hash");
    }
    let hexy = |p: &str| p.len() >= 16 && p.bytes().all(|b| b.is_ascii_hexdigit());
    if token.len() >= 40 && token.contains("::") && token.split(':').any(hexy) {
        return Some("NetNTLM hash");
    }
    None
}

fn redact_hash_tokens(text: &str, r: &mut Redacted) -> String {
    const WRAP: &[char] = &['"', '\'', '`', '(', ')', '[', ']', '{', '}', '<', '>', ',', ';'];
    let mut out = String::with_capacity(text.len());
    for piece in text.split_inclusive(char::is_whitespace) {
        let token = piece.trim_end();
        let mut core = token.trim_matches(WRAP);
        // shadow lines: `user:$6$salt$hash:19000:...` → just the hash field.
        if !core.starts_with('$') {
            if let Some(field) = core.split(':').find(|f| f.starts_with('$')) {
                if hash_kind(field).is_some() {
                    core = field;
                }
            }
        }
        match hash_kind(core) {
            Some(kind) => {
                let at = token.find(core).unwrap_or(0);
                out.push_str(&token[..at]);
                out.push_str(REDACTED);
                out.push_str(&piece[at + core.len()..]);
                r.add(kind, 1);
            }
            None => out.push_str(piece),
        }
    }
    out
}

/// Replace `word` where it stands alone (not inside a longer word).
fn replace_word(text: &str, word: &str) -> (String, usize) {
    let mut out = String::with_capacity(text.len());
    let mut count = 0;
    let mut last = 0;
    for (i, _) in text.match_indices(word) {
        let before = text[..i].bytes().next_back();
        let after = text[i + word.len()..].bytes().next();
        if i < last || before.is_some_and(word_char) || after.is_some_and(word_char) {
            continue;
        }
        out.push_str(&text[last..i]);
        out.push_str(REDACTED);
        count += 1;
        last = i + word.len();
    }
    out.push_str(&text[last..]);
    (out, count)
}

/// Remove loot values (longest first), then anything secret-shaped.
/// Also returns how many loot values were too short to remove safely.
fn redact_all(text: &str, secrets: &[String]) -> (String, Redacted, usize) {
    let mut r = Redacted::default();
    let (mut out, n) = redact_pem(text);
    r.add("private key", n);

    let mut secrets: Vec<&str> = secrets.iter().map(|s| s.trim()).filter(|s| !s.is_empty()).collect();
    secrets.sort_by_key(|s| std::cmp::Reverse(s.len()));
    secrets.dedup();
    let mut too_short = 0;
    for s in secrets {
        let len = s.chars().count();
        let n = if len >= MIN_SECRET_LEN {
            let n = out.matches(s).count();
            if n > 0 {
                out = out.replace(s, REDACTED);
            }
            n
        } else if len >= MIN_WORD_SECRET_LEN {
            let (o, n) = replace_word(&out, s);
            out = o;
            n
        } else {
            too_short += 1;
            0
        };
        r.add("loot value", n);
    }

    let out = redact_hash_tokens(&out, &mut r);
    let (out, n) = redact_hex(&out);
    r.add("hex hash/flag", n);
    (out, r, too_short)
}

/// Redacted text and the number of redactions (test helper).
#[cfg(test)]
fn redact(text: &str, secrets: &[String]) -> (String, usize) {
    let (out, r, _) = redact_all(text, secrets);
    (out, r.total())
}

/// Lines that still look like `password: value` after redaction.
fn secret_warnings(text: &str) -> Vec<String> {
    let redacted = REDACTED.to_ascii_lowercase();
    let mut out = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let lower = line.to_ascii_lowercase();
        let hit = SECRET_WORDS.iter().any(|w| {
            lower.match_indices(w).any(|(i, _)| {
                let rest = lower[i + w.len()..].trim_start();
                let Some(value) = rest.strip_prefix([':', '=']) else { return false };
                let value = value.trim_start().trim_start_matches(['"', '\'', '`']);
                !value.is_empty() && !value.starts_with(&redacted)
            })
        });
        if hit {
            if out.len() == 20 {
                out.push("…and possibly more".into());
                break;
            }
            let shown: String = line.trim().chars().take(100).collect();
            out.push(format!("line {}: {shown}", n + 1));
        }
    }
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
    fn redacts_secret_shapes() {
        let pem = "key:\n-----BEGIN OPENSSH PRIVATE KEY-----\nb3BlbnNzaC1rZXktdjEAAAAA\nAAAA\n-----END OPENSSH PRIVATE KEY-----\nafter\n-----BEGIN CERTIFICATE-----\nMIIB\n-----END CERTIFICATE-----\n";
        let (out, n) = redact(pem, &[]);
        assert_eq!(n, 1);
        assert!(out.starts_with("key:\n[REDACTED]\nafter\n-----BEGIN CERTIFICATE-----"), "{out}");

        let text = "shadow root:$6$abcdefgh$0123456789abcdefABCDEFGHIJ:19000 and `$krb5tgs$23$*svc$CORP$http/web*$ABCDEF0123456789` \
                    plus admin::CORP:1122334455667788:0123456789ABCDEF0123456789ABCDEF:0101000000000000 \
                    sha1 da39a3ee5e6b4b0d3255bfef95601890afd80709 and 0x0123456789abcdef0123456789abcdef. cost $5 ok";
        let (out, _) = redact(text, &[]);
        for leak in ["$6$abcdefgh", "krb5tgs", "1122334455667788", "da39a3ee", "0x0123"] {
            assert!(!out.contains(leak), "{leak} leaked: {out}");
        }
        assert!(out.contains("cost $5 ok"), "{out}");
    }

    #[test]
    fn short_loot_values_are_whole_words_or_warned() {
        let (out, r, short) = redact_all("pin abc used; abcdef stays; xy", &["abc".into(), "xy".into()]);
        assert_eq!(out, "pin [REDACTED] used; abcdef stays; xy");
        assert_eq!(r.total(), 1);
        assert_eq!(short, 1);
        let w = secret_warnings("ok\nThe password: hunter2 worked\npassword: [REDACTED]\nno passwords here");
        assert_eq!(w, ["line 2: The password: hunter2 worked"]);
    }

    #[test]
    fn hex_redaction_is_exact() {
        let (out, n) = redact_hex("a 0123456789abcdef0123456789abcdef b x0123456789abcdef0123456789abcdef 0123456789abcdef0123456789abcdef0 deadbeef");
        assert_eq!(n, 1);
        assert_eq!(out, "a [REDACTED] b x0123456789abcdef0123456789abcdef 0123456789abcdef0123456789abcdef0 deadbeef");
    }
}
