//! Wikilinks: finding `[[links]]` in a note (outside code) and normalizing
//! their targets. Pure functions; the index stores what they return.

use crate::markdown::CodeBlocks;

/// Canonical form of a link target: `[[Folder/Name#Heading|alias]]` → "folder/name".
pub fn normalize_target(t: &str) -> String {
    let t = t.split('|').next().unwrap_or("");
    let t = t.split('#').next().unwrap_or("");
    let t = t.trim().replace('\\', "/");
    let t = t.trim_start_matches('/');
    let t = t.strip_suffix(".md").unwrap_or(t);
    t.to_lowercase()
}

/// Wikilinks in a note (outside code fences), with the line they're on.
pub fn extract_links(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut code = CodeBlocks::default();
    for line in text.lines() {
        if code.in_code(line) {
            continue;
        }
        let mut rest = line;
        while let Some(start) = rest.find("[[") {
            let after = &rest[start + 2..];
            let Some(end) = after.find("]]") else { break };
            let target = normalize_target(&after[..end]);
            if !target.is_empty() && target.len() <= 200 && !out.iter().any(|(t, _)| *t == target) {
                let context: String = line.trim().chars().take(200).collect();
                out.push((target, context));
            }
            rest = &after[end + 2..];
        }
    }
    out
}
