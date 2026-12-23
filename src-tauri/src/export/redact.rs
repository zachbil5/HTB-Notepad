//! Redaction for writeup export (docs/features.md#writeup-export): removes loot values wherever
//! they appear, plus anything secret-shaped (private keys, crypt/Kerberos/
//! NetNTLM hashes, long hex), and flags lines that still look like secrets.

pub const REDACTED: &str = "[REDACTED]";
/// Loot values this long are removed wherever they appear.
const MIN_SECRET_LEN: usize = 4;
/// Shorter loot values (down to this length) are removed as whole words only.
pub(super) const MIN_WORD_SECRET_LEN: usize = 3;
const HEX_LENGTHS: &[usize] = &[32, 40, 64, 128];
const SECRET_WORDS: &[&str] = &["password", "passwd", "pwd", "pass", "secret", "token", "apikey", "api_key", "api-key"];

/// Running tally of the redaction passes.
#[derive(Default)]
pub(super) struct Redacted {
    pub(super) kinds: Vec<(String, usize)>,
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
    pub(super) fn total(&self) -> usize {
        self.kinds.iter().map(|(_, n)| n).sum()
    }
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
pub(super) fn redact_all(text: &str, secrets: &[String]) -> (String, Redacted, usize) {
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

/// Redacted text and the number of redactions (for tests and fuzzing).
#[cfg(any(test, fuzzing))]
pub(crate) fn redact(text: &str, secrets: &[String]) -> (String, usize) {
    let (out, r, _) = redact_all(text, secrets);
    (out, r.total())
}

/// Lines that still look like `password: value` after redaction.
pub(super) fn secret_warnings(text: &str) -> Vec<String> {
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

#[cfg(test)]
mod tests {
    use super::*;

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

    proptest::proptest! {
        /// Wherever a loot value (4+ characters) sits in the text, the export
        /// doesn't contain it. Lower-case so it can't overlap "[REDACTED]".
        #[test]
        fn loot_values_never_survive(
            secret in "[a-z0-9!@#$%^&*_+=-]{4,24}",
            before in "\\PC{0,80}",
            after in "\\PC{0,80}",
        ) {
            let text = format!("{before}{secret}{after}");
            let (out, _, _) = redact_all(&text, std::slice::from_ref(&secret));
            proptest::prop_assert!(!out.contains(&secret), "leaked {secret:?} in {out:?}");
        }

        /// Private-key blocks never survive, whatever surrounds them.
        #[test]
        fn private_keys_never_survive(body in "[A-Za-z0-9+/=\n]{1,200}", before in "\\PC{0,40}") {
            let text = format!("{before}\n-----BEGIN OPENSSH PRIVATE KEY-----\n{body}\n-----END OPENSSH PRIVATE KEY-----\nafter");
            let (out, _, _) = redact_all(&text, &[]);
            proptest::prop_assert!(!out.contains("PRIVATE KEY"), "{out:?}");
        }
    }
}
