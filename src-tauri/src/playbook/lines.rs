//! Changing whole lines of a playbook file while keeping every other byte:
//! untouched lines keep their endings (CRLF stays CRLF, stray '\r's stay)
//! and new lines use the file's own ending. Shared by saving a step's
//! command, adding starter hints and promoting retrospective lessons. Not
//! here: deciding which lines change.

use std::ops::Range;

/// `doc` with each line range replaced by new lines. An empty range
/// inserts; ranges past the end append. Ranges must not overlap. The result
/// always ends with a line ending.
pub(super) fn splice_lines(doc: &str, mut edits: Vec<(Range<usize>, Vec<String>)>) -> String {
    // Split on '\n' alone, not `lines()`, so every line keeps its exact bytes
    // and rejoining gives back the original text plus the changes. The line
    // numbers match `lines()`, which the parser uses.
    let cr = if doc.contains("\r\n") { "\r" } else { "" };
    let mut lines: Vec<String> = doc.split('\n').map(str::to_string).collect();
    if doc.ends_with('\n') {
        lines.pop(); // the empty piece after the final '\n'
    } else if let Some(last) = lines.last_mut() {
        last.push_str(cr); // the last line gets an ending like the rest
    }
    // Bottom first, so earlier line numbers stay valid.
    edits.sort_by_key(|(r, _)| std::cmp::Reverse(r.start));
    for (range, new) in &edits {
        let end = range.end.min(lines.len());
        let start = range.start.min(end);
        lines.splice(start..end, new.iter().map(|l| format!("{l}{cr}")));
    }
    let mut out = lines.join("\n");
    out.push('\n');
    out
}

/// `doc` with each `(line index, lines)` inserted before that line (an index
/// past the end appends).
pub(super) fn insert_lines(doc: &str, inserts: Vec<(usize, Vec<String>)>) -> String {
    splice_lines(doc, inserts.into_iter().map(|(at, new)| (at..at, new)).collect())
}
