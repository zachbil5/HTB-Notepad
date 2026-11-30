//! Inserting whole lines into a playbook file while keeping every existing
//! byte: each line keeps its ending (CRLF stays CRLF, stray '\r's stay) and
//! new lines use the file's own ending. Shared by adding starter hints and
//! promoting retrospective lessons. Not here: deciding where lines go.

/// `doc` with each `(line index, lines)` inserted before that line (an index
/// past the end appends). The result always ends with a line ending.
pub(super) fn insert_lines(doc: &str, mut inserts: Vec<(usize, Vec<String>)>) -> String {
    // Split on '\n' alone, not `lines()`, so every line keeps its exact bytes
    // and rejoining gives back the original text plus the new lines.
    let cr = if doc.contains("\r\n") { "\r" } else { "" };
    let mut lines: Vec<String> = doc.split('\n').map(str::to_string).collect();
    if doc.ends_with('\n') {
        lines.pop(); // the empty piece after the final '\n'
    } else if let Some(last) = lines.last_mut() {
        last.push_str(cr); // the last line gets an ending like the rest
    }
    // Bottom first, so earlier line numbers stay valid.
    inserts.sort_by_key(|a| std::cmp::Reverse(a.0));
    for (at, new) in &inserts {
        let at = (*at).min(lines.len());
        lines.splice(at..at, new.iter().map(|l| format!("{l}{cr}")));
    }
    let mut out = lines.join("\n");
    out.push('\n');
    out
}
