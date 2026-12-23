//! `{{VAR}}` substitution for playbook commands (docs/security.md#safe-command-templating).
//!
//! - Values from validated fields (IP, DOMAIN, PORT...) are inserted as-is.
//! - Other values are inserted as-is only if they contain nothing but
//!   shell-safe characters; otherwise they're single-quoted and reported so
//!   the UI can flag it.
//! - `{{!VAR}}` inserts a value raw, by the playbook author's explicit choice.
//! - Unknown or empty variables are left visible and reported as missing.

use std::collections::BTreeMap;

use serde::Serialize;

pub struct Var {
    pub value: String,
    /// Came from a strictly validated field, so it's safe unquoted.
    pub trusted: bool,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Rendered {
    pub text: String,
    pub missing: Vec<String>,
    pub quoted: Vec<String>,
}

fn is_var_name(s: &str) -> bool {
    (1..=32).contains(&s.len())
        && s.as_bytes()[0].is_ascii_uppercase()
        && s.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
}

fn is_shell_safe(s: &str) -> bool {
    s.chars().all(|c| c.is_ascii_alphanumeric() || "_./:@%+=,-".contains(c))
}

fn shell_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', r"'\''"))
}

fn push_unique(list: &mut Vec<String>, item: &str) {
    if !list.iter().any(|x| x == item) {
        list.push(item.to_string());
    }
}

pub fn render(template: &str, vars: &BTreeMap<String, Var>) -> Rendered {
    let mut out = String::with_capacity(template.len());
    let (mut missing, mut quoted) = (Vec::new(), Vec::new());
    let mut rest = template;
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let Some(end) = after.find("}}") else {
            out.push_str(&rest[start..]);
            rest = "";
            break;
        };
        let inner = &after[..end];
        let (raw, name) = match inner.strip_prefix('!') {
            Some(n) => (true, n),
            None => (false, inner),
        };
        if !is_var_name(name) {
            out.push_str("{{");
            rest = after;
            continue;
        }
        match vars.get(name).filter(|v| !v.value.is_empty()) {
            Some(v) if raw || v.trusted || is_shell_safe(&v.value) => out.push_str(&v.value),
            Some(v) => {
                out.push_str(&shell_quote(&v.value));
                push_unique(&mut quoted, name);
            }
            None => {
                out.push_str(&rest[start..start + 2 + end + 2]);
                push_unique(&mut missing, name);
            }
        }
        rest = &after[end + 2..];
    }
    out.push_str(rest);
    Rendered { text: out, missing, quoted }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vars(list: &[(&str, &str, bool)]) -> BTreeMap<String, Var> {
        list.iter().map(|(k, v, t)| (k.to_string(), Var { value: v.to_string(), trusted: *t })).collect()
    }

    #[test]
    fn substitutes_and_quotes() {
        let v = vars(&[
            ("IP", "10.10.10.3", true),
            ("WL", "/usr/share/wordlists/x.txt", false),
            ("NOTE", "a b; rm -rf ~", false),
            ("Q", "it's", false),
            ("EMPTY", "", false),
        ]);
        let r = render("scan {{IP}} -w {{WL}} {{NOTE}} {{Q}} {{!NOTE}} {{EMPTY}} {{NOPE}} {{lower}} {{ x", &v);
        assert_eq!(
            r.text,
            "scan 10.10.10.3 -w /usr/share/wordlists/x.txt 'a b; rm -rf ~' 'it'\\''s' a b; rm -rf ~ {{EMPTY}} {{NOPE}} {{lower}} {{ x"
        );
        assert_eq!(r.quoted, ["NOTE", "Q"]);
        assert_eq!(r.missing, ["EMPTY", "NOPE"]);
    }

    /// Undo POSIX shell quoting for a single word: '...' runs and \' escapes,
    /// or a bare word. None if the text isn't exactly one word.
    fn shell_unquote(word: &str) -> Option<String> {
        if !word.starts_with('\'') {
            return word.chars().all(|c| c.is_ascii_alphanumeric() || "_./:@%+=,-".contains(c)).then(|| word.to_string());
        }
        let mut out = String::new();
        let mut rest = word;
        while !rest.is_empty() {
            if let Some(r) = rest.strip_prefix("\\'") {
                out.push('\'');
                rest = r;
                continue;
            }
            // Anything else must be a '...' run; unquoted text means more than one word.
            let r = rest.strip_prefix('\'')?;
            let end = r.find('\'')?;
            out.push_str(&r[..end]);
            rest = &r[end + 1..];
        }
        Some(out)
    }

    proptest::proptest! {
        /// Any untrusted value (box or profile variable) renders as a single
        /// shell word that decodes to exactly that value: no injection.
        #[test]
        fn untrusted_values_render_as_one_shell_word(value in "\\PC{1,60}") {
            let v = vars(&[("X", &value, false)]);
            let r = render("cmd {{X}}", &v);
            let word = r.text.strip_prefix("cmd ").expect("prefix kept");
            proptest::prop_assert_eq!(shell_unquote(word), Some(value));
        }
    }
}
