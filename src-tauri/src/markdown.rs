//! Markdown structure shared by the index, export, playbooks and timeline:
//! fenced code blocks and ATX headings. Cleaning untrusted text is in
//! `text.rs`; this module only reads and writes structure.

/// An opening code fence: ``` or ~~~, three or more.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fence {
    ch: char,
    len: usize,
}

impl Fence {
    /// The fence this line opens, if it is a fence line (any indentation,
    /// optional info string such as `bash`).
    pub fn open(line: &str) -> Option<Self> {
        let t = line.trim_start();
        let ch = t.chars().next().filter(|c| *c == '`' || *c == '~')?;
        let len = t.chars().take_while(|c| *c == ch).count();
        (len >= 3).then_some(Self { ch, len })
    }

    /// A closing fence uses the same character, is at least as long as the
    /// opening one and has nothing else on the line. So a ```` block can
    /// contain ``` lines, which is how pasted output is stored (`fenced`).
    pub fn is_closed_by(&self, line: &str) -> bool {
        let t = line.trim();
        t.chars().count() >= self.len && t.chars().all(|c| c == self.ch)
    }
}

/// Tracks fenced code blocks while walking a document line by line.
#[derive(Debug, Default)]
pub struct CodeBlocks {
    open: Option<Fence>,
}

impl CodeBlocks {
    /// Whether `line` is part of a code block (its fence lines included).
    /// Call once per line, in order.
    pub fn in_code(&mut self, line: &str) -> bool {
        match self.open {
            Some(f) => {
                if f.is_closed_by(line) {
                    self.open = None;
                }
                true
            }
            None => {
                self.open = Fence::open(line);
                self.open.is_some()
            }
        }
    }

    /// The line that would close the block still open after the last line
    /// walked, if one is: so text appended after it isn't swallowed.
    pub fn closer(&self) -> Option<String> {
        self.open.map(|f| std::iter::repeat_n(f.ch, f.len).collect())
    }
}

/// An ATX heading: `## Title` → `(2, "Title")`. One to six `#` followed by
/// a space; the caller decides whether the line is inside code.
pub fn heading(line: &str) -> Option<(usize, &str)> {
    let level = line.chars().take_while(|c| *c == '#').count();
    if !(1..=6).contains(&level) {
        return None;
    }
    line[level..].strip_prefix(' ').map(|text| (level, text))
}

/// Wrap text in a backtick fence longer than any backtick run inside it, so
/// pasted output can never close the fence early.
pub fn fenced(lang: &str, text: &str) -> String {
    let longest = text.split(|c| c != '`').map(str::len).max().unwrap_or(0);
    let fence = "`".repeat(longest.max(2) + 1);
    format!("{fence}{lang}\n{text}\n{fence}")
}

/// One line of untrusted text as an inline code span: newlines become spaces
/// and the backtick run is longer than any inside, so it can't add markup or
/// links (a file name like `a]]b [[x]]` stays literal).
pub fn inline_code(text: &str) -> String {
    let text: String = text.chars().map(|c| if c == '\n' || c == '\r' { ' ' } else { c }).collect();
    let longest = text.split(|c| c != '`').map(str::len).max().unwrap_or(0);
    let ticks = "`".repeat(longest + 1);
    // A space on each side keeps a leading or trailing backtick literal.
    format!("{ticks} {text} {ticks}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn code_mask(doc: &str) -> Vec<bool> {
        let mut blocks = CodeBlocks::default();
        doc.lines().map(|l| blocks.in_code(l)).collect()
    }

    #[test]
    fn fences_nest_by_length_and_character() {
        assert_eq!(code_mask("a\n```\nx\n```\nb"), [false, true, true, true, false]);
        // A longer fence holds shorter ones: the inner ``` lines are content.
        assert_eq!(code_mask("````\n```\n# no\n```\n````\nafter"), [true, true, true, true, true, false]);
        // ~~~ is only closed by ~~~, and an info string doesn't close a block.
        assert_eq!(code_mask("~~~\n```\n```bash\n~~~\nb"), [true, true, true, true, false]);
        // Unclosed: the rest of the document is code.
        assert_eq!(code_mask("```py\nx"), [true, true]);
        assert_eq!(code_mask("``not a fence``\nb"), [false, false]);
    }

    #[test]
    fn headings() {
        assert_eq!(heading("# Title"), Some((1, "Title")));
        assert_eq!(heading("### Deep"), Some((3, "Deep")));
        for not in ["#nospace", "####### seven", "text # no", " # indented", "#"] {
            assert_eq!(heading(not), None, "{not:?}");
        }
    }

    #[test]
    fn fenced_outlasts_inner_backticks() {
        assert_eq!(fenced("bash", "ls"), "```bash\nls\n```");
        let out = fenced("", "a ```` b");
        assert!(out.starts_with("`````\n") && out.ends_with("\n`````"), "{out}");
        let mut blocks = CodeBlocks::default();
        assert!(out.lines().all(|l| blocks.in_code(l)));
    }

    #[test]
    fn inline_code_outlasts_inner_backticks() {
        assert_eq!(inline_code("x.txt"), "` x.txt `");
        assert_eq!(inline_code("a``b\nc"), "``` a``b c ```");
    }

    proptest::proptest! {
        /// Whatever is inside, `fenced` output is one code block from first
        /// line to last: pasted output can't break out of it.
        #[test]
        fn fenced_text_never_escapes(lines in proptest::collection::vec("(`{3,6}[a-z]{0,4}|~{3,5}|[a-z `~]{0,12})", 0..8)) {
            let text = lines.join("\n");
            let out = fenced("", &text);
            let mut blocks = CodeBlocks::default();
            let lines: Vec<&str> = out.lines().collect();
            for (i, line) in lines.iter().enumerate() {
                proptest::prop_assert!(blocks.in_code(line), "line {i} escaped: {out:?}");
            }
            // ...and the block is closed afterwards.
            proptest::prop_assert!(!blocks.in_code("after"));
        }
    }
}
