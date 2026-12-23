//! Cleaning untrusted text before it reaches the vault or the clipboard:
//! pasted tool output, scan banners and loot cells (docs/security.md#safe-command-templating). Markdown
//! structure is in `markdown.rs`.

/// Bidi overrides and zero-width characters can disguise a name or command.
pub fn is_deceptive(ch: char) -> bool {
    matches!(ch, '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{FEFF}')
}

/// Remove ANSI escape sequences and control characters from pasted text.
/// Newlines and tabs survive; CRLF and lone CR become LF.
pub fn sanitize(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\u{1b}' => match chars.next() {
                // CSI: ESC [ params... final byte (0x40-0x7E)
                Some('[') => {
                    for n in chars.by_ref() {
                        if ('\u{40}'..='\u{7e}').contains(&n) {
                            break;
                        }
                    }
                }
                // OSC: ESC ] ... terminated by BEL or ESC \
                Some(']') => {
                    while let Some(n) = chars.next() {
                        if n == '\u{7}' {
                            break;
                        }
                        if n == '\u{1b}' {
                            if chars.peek() == Some(&'\\') {
                                chars.next();
                            }
                            break;
                        }
                    }
                }
                _ => {} // two-character escape: drop both
            },
            '\r' => {
                if chars.peek() != Some(&'\n') {
                    out.push('\n');
                }
            }
            '\n' | '\t' => out.push(c),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out
}

/// One line of plain text: sanitized, no invisible characters, newlines and
/// tabs become spaces, trimmed and capped at `max` characters. Inner spacing
/// is kept (it can matter, e.g. in a password).
pub fn one_line(s: &str, max: usize) -> String {
    let s: String = sanitize(s)
        .chars()
        .filter(|c| !is_deceptive(*c))
        .map(|c| if c == '\n' || c == '\t' { ' ' } else { c })
        .collect();
    s.trim().chars().take(max).collect()
}

/// Runs of whitespace become one space.
pub fn collapse_whitespace(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// First letter upper-case: "linux" → "Linux".
pub fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_strips_escapes_and_controls() {
        assert_eq!(sanitize("\u{1b}[31mred\u{1b}[0m\r\nok\u{7}\u{1b}]0;title\u{7}\tx\ry"), "red\nok\tx\ny");
    }

    #[test]
    fn one_line_keeps_inner_spacing() {
        assert_eq!(one_line("  pa  ss\u{200B}\nword\t ", 100), "pa  ss word");
        assert_eq!(one_line("abcdef", 3), "abc");
        assert_eq!(collapse_whitespace(" a \n\t b  "), "a b");
        assert_eq!(capitalize("linux"), "Linux");
        assert_eq!(capitalize(""), "");
    }
}
