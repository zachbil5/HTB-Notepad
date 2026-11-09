//! loot.md ↔ `Loot`: reading the markdown tables and lists, and rewriting
//! only those blocks so any other text in the file is kept.

use super::model::{Credential, HashEntry, Loot, MAX_ROWS};

fn escape_cell(s: &str) -> String {
    s.replace('|', "\\|")
}

fn split_row(line: &str) -> Vec<String> {
    let inner = line.trim().trim_start_matches('|');
    let inner = inner.strip_suffix('|').filter(|r| !r.ends_with('\\')).unwrap_or(inner);
    let mut cells = Vec::new();
    let mut cur = String::new();
    let mut chars = inner.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&'|') => {
                cur.push('|');
                chars.next();
            }
            '|' => cells.push(std::mem::take(&mut cur).trim().to_string()),
            c => cur.push(c),
        }
    }
    cells.push(cur.trim().to_string());
    cells
}

fn is_separator(cells: &[String]) -> bool {
    cells.iter().all(|c| !c.is_empty() && c.chars().all(|ch| ch == '-' || ch == ':'))
}

/// (heading line index, end line index exclusive) of a `## Name` section.
fn section(lines: &[String], name: &str) -> Option<(usize, usize)> {
    let start = lines.iter().position(|l| {
        l.trim().strip_prefix("## ").is_some_and(|h| h.trim().eq_ignore_ascii_case(name))
    })?;
    let end = lines[start + 1..]
        .iter()
        .position(|l| l.starts_with("## ") || l.starts_with("# "))
        .map_or(lines.len(), |i| start + 1 + i);
    Some((start, end))
}

fn table_rows(lines: &[String], name: &str) -> Vec<Vec<String>> {
    let Some((s, e)) = section(lines, name) else { return Vec::new() };
    lines[s + 1..e]
        .iter()
        .filter(|l| l.trim_start().starts_with('|'))
        .map(|l| split_row(l))
        .skip(1) // header row
        .filter(|cells| !is_separator(cells))
        .take(MAX_ROWS)
        .collect()
}

fn list_items(lines: &[String], name: &str) -> Vec<String> {
    let Some((s, e)) = section(lines, name) else { return Vec::new() };
    lines[s + 1..e]
        .iter()
        .filter_map(|l| l.trim_start().strip_prefix("- ").or_else(|| l.trim_start().strip_prefix("* ")))
        .map(|i| i.trim().to_string())
        .filter(|i| !i.is_empty())
        .take(MAX_ROWS)
        .collect()
}

fn flag_value(lines: &[String], which: &str) -> String {
    let Some((s, e)) = section(lines, "Flags") else { return String::new() };
    lines[s + 1..e]
        .iter()
        .find_map(|l| {
            let t = l.trim_start().strip_prefix("- ")?;
            let (k, v) = t.split_once(':')?;
            k.trim().eq_ignore_ascii_case(which).then(|| v.trim().trim_matches('`').to_string())
        })
        .unwrap_or_default()
}

pub fn parse(doc: &str) -> Loot {
    let lines: Vec<String> = doc.lines().map(str::to_string).collect();
    let cell = |row: &[String], i: usize| row.get(i).cloned().unwrap_or_default();
    Loot {
        credentials: table_rows(&lines, "Credentials")
            .iter()
            .map(|r| Credential { service: cell(r, 0), username: cell(r, 1), secret: cell(r, 2), source: cell(r, 3) })
            .filter(|c| !(c.service.is_empty() && c.username.is_empty() && c.secret.is_empty()))
            .collect(),
        users: list_items(&lines, "Users"),
        hashes: table_rows(&lines, "Hashes")
            .iter()
            .map(|r| HashEntry { user: cell(r, 0), hash: cell(r, 1), kind: cell(r, 2), cracked: cell(r, 3) })
            .filter(|h| !h.hash.is_empty())
            .collect(),
        user_flag: flag_value(&lines, "user"),
        root_flag: flag_value(&lines, "root"),
    }
}

/// Replace the lines in a section that match `owned` with `block` (placed
/// where the first matching line was), creating the section if needed.
fn replace_block(lines: &mut Vec<String>, name: &str, owned: impl Fn(&str) -> bool, block: Vec<String>) {
    let Some((s, e)) = section(lines, name) else {
        if lines.last().is_some_and(|l| !l.trim().is_empty()) {
            lines.push(String::new());
        }
        lines.push(format!("## {name}"));
        lines.push(String::new());
        lines.extend(block);
        return;
    };
    let first = (s + 1..e).find(|&i| owned(&lines[i]));
    let kept: Vec<String> = lines[s + 1..e].iter().filter(|l| !owned(l)).cloned().collect();
    let insert_at = match first {
        Some(i) => lines[s + 1..i].iter().filter(|l| !owned(l)).count(),
        None => kept.iter().position(|l| !l.trim().is_empty()).unwrap_or(kept.len()).min(1),
    };
    let mut body = kept;
    let at = insert_at.min(body.len());
    body.splice(at..at, block);
    // Keep a blank line before the next heading.
    if e < lines.len() && body.last().is_some_and(|l| !l.trim().is_empty()) {
        body.push(String::new());
    }
    lines.splice(s + 1..e, body);
}

fn table(header: &[&str], rows: Vec<Vec<String>>) -> Vec<String> {
    let mut out = vec![format!("| {} |", header.join(" | ")), format!("|{}", "---|".repeat(header.len()))];
    out.extend(rows.into_iter().map(|r| format!("| {} |", r.iter().map(|c| escape_cell(c)).collect::<Vec<_>>().join(" | "))));
    out
}

pub fn render(doc: &str, loot: &Loot) -> String {
    let mut lines: Vec<String> = doc.lines().map(str::to_string).collect();
    let is_table = |l: &str| l.trim_start().starts_with('|');
    let is_item = |l: &str| l.trim_start().starts_with("- ") || l.trim_start().starts_with("* ");
    let is_flag = |l: &str| {
        let t = l.trim_start();
        ["- user:", "- root:"].iter().any(|p| t.to_ascii_lowercase().starts_with(p))
    };

    let creds = loot.credentials.iter().map(|c| vec![c.service.clone(), c.username.clone(), c.secret.clone(), c.source.clone()]).collect();
    replace_block(&mut lines, "Credentials", is_table, table(&["Service", "Username", "Password / Hash", "Source"], creds));
    replace_block(&mut lines, "Users", is_item, loot.users.iter().map(|u| format!("- {u}")).collect());
    let hashes = loot.hashes.iter().map(|h| vec![h.user.clone(), h.hash.clone(), h.kind.clone(), h.cracked.clone()]).collect();
    replace_block(&mut lines, "Hashes", is_table, table(&["User", "Hash", "Type", "Cracked"], hashes));
    let flag_line = |k: &str, v: &str| if v.is_empty() { format!("- {k}:") } else { format!("- {k}: {v}") };
    replace_block(&mut lines, "Flags", is_flag, vec![flag_line("user", &loot.user_flag), flag_line("root", &loot.root_flag)]);

    let mut out = lines.join("\n");
    out.push('\n');
    out
}
