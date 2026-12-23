//! The text of an evidence note, and the line that links a target note to it
//! (docs/features.md#tool-output-as-evidence). Pure: text in, text out. The output is already cleaned
//! (`text::sanitize`); here it's only fenced so it can't break out.

use crate::markdown::{fenced, heading, CodeBlocks};

/// The heading the links go under, in the box or service note.
const SECTION: &str = "Evidence";

/// The evidence note: a heading, where it came from, and the output fenced.
/// `tool` is a validated tool name; `source` is already inert markdown.
pub fn note_doc(tool: &str, time: &str, source: &str, output: &str) -> String {
    format!("# {tool} · {time}\n\nSource: {source}\n\n{}\n", fenced("", output))
}

/// `doc` with `line` added under its `## Evidence` heading (outside code),
/// after the last line already there. Without that heading, one is added at
/// the end, after closing any code block left open by hand, so the line is
/// never swallowed by code.
pub fn link_into(doc: &str, line: &str) -> String {
    let lines: Vec<&str> = doc.lines().collect();
    let mut blocks = CodeBlocks::default();
    let mut start = None;
    let mut end = None;
    for (i, l) in lines.iter().enumerate() {
        if blocks.in_code(l) {
            continue;
        }
        let Some((level, title)) = heading(l) else { continue };
        match start {
            None if level == 2 && title.trim().eq_ignore_ascii_case(SECTION) => start = Some(i),
            Some(_) if level <= 2 => {
                end = Some(i);
                break;
            }
            _ => {}
        }
    }
    // Only a section running to the end of the document can still be in an
    // open code block; any other ends at a heading outside code.
    let closer = if end.is_none() { blocks.closer() } else { None };
    let Some(start) = start.filter(|_| closer.is_none()) else {
        let mut out = doc.trim_end().to_string();
        if let Some(c) = closer {
            out.push('\n');
            out.push_str(&c);
        }
        if !out.is_empty() {
            out.push_str("\n\n");
        }
        return format!("{out}## {SECTION}\n\n{line}\n");
    };
    let end = end.unwrap_or(lines.len());
    let last = (start + 1..end).rev().find(|&i| !lines[i].trim().is_empty()).unwrap_or(start);
    let mut out: Vec<&str> = lines[..=last].to_vec();
    if last == start {
        out.push("");
    }
    out.push(line);
    if last + 1 < lines.len() && !lines[last + 1].trim().is_empty() {
        out.push("");
    }
    out.extend(&lines[last + 1..]);
    out.join("\n") + "\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    const LINK: &str = "- 2026-12-12 10:00 · dig: [[boxes/B/scans/x-dig]]";

    #[test]
    fn adds_the_section_once_then_appends_to_it() {
        let once = link_into("# 80/tcp · http\n\n## Notes\n\nhello\n", LINK);
        assert_eq!(once, format!("# 80/tcp · http\n\n## Notes\n\nhello\n\n## Evidence\n\n{LINK}\n"));
        let twice = link_into(&once, "- second");
        assert!(twice.ends_with(&format!("## Evidence\n\n{LINK}\n- second\n")), "{twice}");
    }

    #[test]
    fn inserts_before_the_next_section() {
        let doc = "## Evidence\n\n- old\n\n## Notes\n\ntext\n";
        assert_eq!(link_into(doc, "- new"), "## Evidence\n\n- old\n- new\n\n## Notes\n\ntext\n");
        assert_eq!(link_into("## Evidence\n## Next\n", "- new"), "## Evidence\n\n- new\n\n## Next\n");
    }

    #[test]
    fn headings_in_code_and_open_blocks_dont_count() {
        let doc = "```\n## Evidence\n```\n";
        assert_eq!(link_into(doc, "- l"), "```\n## Evidence\n```\n\n## Evidence\n\n- l\n");
        // A block left open by hand is closed before the new section.
        assert_eq!(link_into("## Evidence\n\n````\nx", "- l"), "## Evidence\n\n````\nx\n````\n\n## Evidence\n\n- l\n");
    }

    fn outside_code(doc: &str, line: &str) -> bool {
        let mut blocks = CodeBlocks::default();
        doc.lines().any(|l| !blocks.in_code(l) && l == line)
    }

    proptest::proptest! {
        /// Whatever the tool output, it stays inside one code block: every
        /// line from the fence to the end is code, and text after isn't.
        #[test]
        fn output_never_escapes_the_note(lines in proptest::collection::vec("(`{3,6}[a-z]{0,4}|~{3,5}|#{1,3} [a-z]{0,6}|\\[\\[[a-z]{0,4}\\]\\]|[a-z `~#]{0,12})", 0..10)) {
            let doc = note_doc("dig", "2026-12-12 10:00", "pasted output", &lines.join("\n"));
            let mut blocks = CodeBlocks::default();
            let body: Vec<&str> = doc.lines().skip(4).collect();
            for (i, l) in body.iter().enumerate() {
                proptest::prop_assert!(blocks.in_code(l), "line {i} escaped: {doc:?}");
            }
            proptest::prop_assert!(!blocks.in_code("## after"));
        }

        /// Whatever the target note looks like (open fences, stray headings),
        /// the link lands outside code, once.
        #[test]
        fn link_is_never_inside_code(lines in proptest::collection::vec("(`{3,5}|~{3}|## Evidence|## Notes|# T|- x|[a-z ]{0,8})", 0..12)) {
            let out = link_into(&lines.join("\n"), LINK);
            proptest::prop_assert!(outside_code(&out, LINK), "{out:?}");
            proptest::prop_assert_eq!(out.matches(LINK).count(), 1);
        }
    }
}
