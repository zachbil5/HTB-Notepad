//! Typed validation for box values, and the rule for file and folder names.
//! Box values end up in commands you paste into a terminal (M2), so they're
//! checked strictly on the way in (docs/security.md#safe-command-templating).
//! Every vault path and inbox file name passes `validate_component`.

use std::net::IpAddr;

use crate::error::{AppError, Result};
use crate::text::is_deceptive;

fn invalid(field: &str, why: String) -> AppError {
    AppError::Rejected(format!("{field}: {why}"))
}

/// Validate a single path component (file or folder name).
pub fn validate_component(c: &str) -> Result<()> {
    let bad = |why: &str| Err(AppError::InvalidPath(format!("{c:?}: {why}")));
    if c.is_empty() {
        return bad("empty name");
    }
    if c.len() > 255 {
        return bad("name too long");
    }
    if c.starts_with('.') {
        return bad("names starting with '.' are reserved");
    }
    if c.starts_with(' ') || c.ends_with(' ') || c.ends_with('.') {
        return bad("leading/trailing spaces or trailing dots are not allowed");
    }
    if c.chars().any(|ch| ch.is_control() || is_deceptive(ch) || "<>:\"/\\|?*".contains(ch)) {
        return bad("contains a forbidden character");
    }
    let stem = c.split('.').next().unwrap_or("").trim_end().to_ascii_uppercase();
    // COM¹-³ / LPT¹-³ (superscript digits) are device names on Windows too.
    let numbered = (stem.starts_with("COM") || stem.starts_with("LPT"))
        && matches!(&stem[3..], "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "\u{b9}" | "\u{b2}" | "\u{b3}");
    let device = numbered || matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$");
    if device {
        return bad("reserved device name");
    }
    Ok(())
}

pub fn ip(s: &str) -> Result<String> {
    s.trim().parse::<IpAddr>().map(|ip| ip.to_string()).map_err(|_| invalid("IP", format!("{s:?} is not a valid IPv4/IPv6 address")))
}

pub fn hostname(s: &str) -> Result<String> {
    let h = s.trim().trim_end_matches('.').to_ascii_lowercase();
    let ok = !h.is_empty()
        && h.len() <= 253
        && h.split('.').all(|l| {
            !l.is_empty()
                && l.len() <= 63
                && !l.starts_with('-')
                && !l.ends_with('-')
                && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        });
    if ok {
        Ok(h)
    } else {
        Err(invalid("hostname", format!("{s:?} is not a valid hostname")))
    }
}

pub fn box_name(s: &str) -> Result<String> {
    let n = s.trim();
    let ok = !n.is_empty()
        && n.len() <= 64
        && n.chars().next().is_some_and(|c| c.is_ascii_alphanumeric())
        && n.chars().all(|c| c.is_ascii_alphanumeric() || " ._-".contains(c));
    if !ok {
        return Err(invalid("box name", format!("{n:?} must be 1-64 letters, digits, spaces, '.', '_' or '-'")));
    }
    validate_component(n)?;
    Ok(n.to_string())
}

/// Built-in variables that come from box fields rather than the vars map.
const BUILT_IN: &[&str] = &["IP", "DOMAIN", "BOX", "PORT", "PROTO", "SERVICE"];

pub fn var_name(s: &str) -> Result<String> {
    let n = s.trim();
    let ok = (1..=32).contains(&n.len())
        && n.as_bytes()[0].is_ascii_uppercase()
        && n.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_');
    if !ok {
        return Err(invalid("variable", format!("{n:?} must be UPPER_SNAKE_CASE (max 32 chars)")));
    }
    if BUILT_IN.contains(&n) {
        return Err(invalid("variable", format!("{n} is built in; set it in the box fields")));
    }
    Ok(n.to_string())
}

pub fn var_value(s: &str) -> Result<String> {
    if s.len() > 512 {
        return Err(invalid("variable", "value longer than 512 characters".into()));
    }
    if s.chars().any(|c| c.is_control() || is_deceptive(c)) {
        return Err(invalid("variable", "value contains control or invisible characters".into()));
    }
    Ok(s.to_string())
}

/// The tool an evidence note came from (`gobuster`, `enum4linux-ng`): it
/// becomes part of a file name and a heading (docs/features.md#tool-output-as-evidence), so only
/// lower-case letters, digits, '-', '_' and '.', starting with a letter or digit.
pub fn tool_name(s: &str) -> Result<String> {
    let n = s.trim().to_ascii_lowercase();
    let ok = (1..=24).contains(&n.len())
        && n.as_bytes()[0].is_ascii_alphanumeric()
        && n.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"-_.".contains(&b))
        && !n.ends_with('.');
    if !ok {
        return Err(invalid("tool", format!("{n:?} must be 1-24 letters, digits, '-', '_' or '.'")));
    }
    validate_component(&n)?;
    Ok(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ips() {
        assert_eq!(ip(" 10.10.10.3 ").unwrap(), "10.10.10.3");
        assert_eq!(ip("dead:beef::1").unwrap(), "dead:beef::1");
        for bad in ["10.10.10", "10.10.10.256", "lame.htb", "10.10.10.3;id", ""] {
            assert!(ip(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn hostnames() {
        assert_eq!(hostname("Lame.HTB.").unwrap(), "lame.htb");
        assert_eq!(hostname("dc01").unwrap(), "dc01");
        for bad in ["a.htb;curl x|sh", "a..htb", "-a.htb", "a b.htb", "$(id).htb", "a.htb\nb.htb", ""] {
            assert!(hostname(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn box_names() {
        assert!(box_name("Lame").is_ok());
        assert!(box_name("Active Directory 101").is_ok());
        for bad in ["", "../x", "a/b", ".hidden", "con", "x;y", &"a".repeat(65)] {
            assert!(box_name(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn vars() {
        assert!(var_name("LPORT").is_ok());
        for bad in ["lport", "1X", "IP", "DOMAIN", "A-B", ""] {
            assert!(var_name(bad).is_err(), "{bad:?}");
        }
        assert!(var_value("4444").is_ok());
        assert!(var_value("a\nb").is_err());
        assert!(var_value("x\u{202E}y").is_err());
    }

    #[test]
    fn tool_names() {
        assert_eq!(tool_name(" Gobuster ").unwrap(), "gobuster");
        assert_eq!(tool_name("enum4linux-ng").unwrap(), "enum4linux-ng");
        for bad in ["", "-x", ".x", "x.", "a b", "a/b", "a]]b", "a`b", "con", &"a".repeat(25)] {
            assert!(tool_name(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn rejects_bad_components() {
        for bad in [
            "",
            ".",
            "..",
            ".git",
            "a/b",
            "a\\b",
            "C:",
            "con",
            "NUL.md",
            "com1.txt",
            "x ",
            " x",
            "x.",
            "a\u{202E}gpj.md",
            "zero\u{200B}width",
            "tab\tname",
            "q?",
            "*",
            "COM\u{b9}",
            "lpt\u{b3}.md",
            "CONIN$",
            "conout$.md",
        ] {
            assert!(validate_component(bad).is_err(), "{bad:?} should be rejected");
        }
        for ok in ["Lame", "Welcome.md", "80-http.md", "SUID abuse.md", "connection.md", "com10"] {
            assert!(validate_component(ok).is_ok(), "{ok:?} should be accepted");
        }
    }

    proptest::proptest! {
        /// Whatever name is offered, an accepted one has none of the dangerous
        /// shapes: separators, streams, dot names, trailing dots/spaces, devices.
        #[test]
        fn accepted_names_are_safe(
            // Ordinary words mixed with every dangerous piece, so most cases are
            // one bad fragment away from a valid name.
            pieces in proptest::collection::vec(
                "(notes|Lame|x\\.md|a-b_c|CON|nul|com1|lpt¹|\\.|\\.\\.| |:|/|\\\\|<|>|\\||\\?|\\*|\u{0}|\u{1f}|\u{200b}|\u{202e})",
                1..5,
            )
        ) {
            let name = pieces.concat();
            if validate_component(&name).is_ok() {
                proptest::prop_assert!(!name.is_empty());
                proptest::prop_assert!(!name.contains(['/', '\\', ':', '<', '>', '|', '?', '*']));
                proptest::prop_assert!(!name.starts_with('.') && !name.ends_with('.') && !name.ends_with(' '));
                let hidden = name.chars().any(|c| c.is_control() || c == '\u{200b}' || c == '\u{202e}');
                proptest::prop_assert!(!hidden, "{:?}", name);
            }
        }
    }
}
