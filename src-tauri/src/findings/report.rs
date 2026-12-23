//! A box's report (docs/features.md#findings): `boxes/<Name>/findings.md`, one
//! `## Title` section per finding. Right under the heading come optional
//! `severity:`, `control:`, `technique: [[Name]]` and `source:` lines; the
//! rest of the section is the evidence, in your words. It's an ordinary
//! note you can edit by hand. Saving or deleting a finding changes only
//! that section's lines (`lines::splice_lines`), so the rest of the file
//! keeps its bytes. Not here: suggestions (the facade) or technique
//! mappings (mapping.rs).

use serde::{Deserialize, Serialize};

use crate::boxes;
use crate::error::{AppError, Result};
use crate::lines::splice_lines;
use crate::markdown::{self, CodeBlocks};
use crate::text;
use crate::vault::Vault;

use super::{Severity, MAX_CONTROL_CHARS, MAX_TITLE_CHARS};

const MAX_EVIDENCE_CHARS: usize = 4000;
const MAX_NAME_CHARS: usize = 120;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportFinding {
    /// Its place in the file, for editing or deleting it.
    pub index: usize,
    pub title: String,
    pub severity: Option<Severity>,
    pub control: String,
    /// A technique note's name, written as `[[Name]]`.
    pub technique: Option<String>,
    /// Where it came from: `lead <time>` or `step <key>`, so the same lead
    /// or step isn't suggested again.
    pub source: Option<String>,
    pub evidence: String,
    #[serde(skip)]
    lines: std::ops::Range<usize>,
}

/// What the Add/Edit form sends.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FindingInput {
    pub title: String,
    pub severity: Option<Severity>,
    #[serde(default)]
    pub control: String,
    pub technique: Option<String>,
    pub source: Option<String>,
    #[serde(default)]
    pub evidence: String,
}

/// `[[Name]]` or `Name` → `Name`.
fn link_name(v: &str) -> String {
    v.trim().trim_start_matches("[[").trim_end_matches("]]").trim().to_string()
}

/// Every finding in a findings.md, in file order. Pure.
pub fn parse(doc: &str) -> Vec<ReportFinding> {
    let lines: Vec<&str> = doc.lines().collect();
    let mut code = CodeBlocks::default();
    // Where each `## ` heading (outside code) starts, and the end of the
    // last section: the next level-1 or level-2 heading, or the file's end.
    let mut starts: Vec<usize> = Vec::new();
    let mut ends: Vec<usize> = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        if code.in_code(line) {
            continue;
        }
        if let Some((level, _)) = markdown::heading(line) {
            if level <= 2 && starts.len() > ends.len() {
                ends.push(i);
            }
            if level == 2 {
                starts.push(i);
            }
        }
    }
    if starts.len() > ends.len() {
        ends.push(lines.len());
    }
    starts
        .iter()
        .zip(&ends)
        .enumerate()
        .map(|(index, (&start, &end))| {
            let title = markdown::heading(lines[start]).map(|(_, t)| t.trim().to_string()).unwrap_or_default();
            let mut f = ReportFinding {
                index,
                title,
                severity: None,
                control: String::new(),
                technique: None,
                source: None,
                evidence: String::new(),
                lines: start..end,
            };
            let mut body = start + 1;
            while body < end {
                let Some((key, value)) = lines[body].split_once(':') else { break };
                let value = value.trim();
                match key.trim() {
                    "severity" => f.severity = Severity::parse(value),
                    "control" => f.control = value.to_string(),
                    "technique" => f.technique = Some(link_name(value)).filter(|n| !n.is_empty()),
                    "source" => f.source = Some(value.to_string()).filter(|s| !s.is_empty()),
                    _ => break,
                }
                body += 1;
            }
            f.evidence = lines[body..end].join("\n").trim().to_string();
            f
        })
        .collect()
}

/// Clean the form's input the way every note field is cleaned; refuse what
/// can't be written safely.
fn clean(input: &FindingInput) -> Result<FindingInput> {
    let one = |s: &str, max| text::collapse_whitespace(&text::one_line(s, max));
    let title = one(&input.title, MAX_TITLE_CHARS);
    if title.is_empty() {
        return Err(AppError::Rejected("a finding needs a title".into()));
    }
    let technique = input.technique.as_deref().map(|t| one(t, MAX_NAME_CHARS)).filter(|t| !t.is_empty());
    if technique.as_deref().is_some_and(|t| t.contains(['[', ']', '|', '/', '\\'])) {
        return Err(AppError::Rejected("a technique name can't contain [ ] | / or \\".into()));
    }
    let evidence: String = text::sanitize(&input.evidence).chars().filter(|c| !text::is_deceptive(*c)).take(MAX_EVIDENCE_CHARS).collect();
    Ok(FindingInput {
        title,
        severity: input.severity,
        control: one(&input.control, MAX_CONTROL_CHARS),
        technique,
        source: input.source.as_deref().map(|s| one(s, MAX_NAME_CHARS)).filter(|s| !s.is_empty()),
        evidence: evidence.trim().to_string(),
    })
}

/// A finding's section: heading, its fields, then the evidence. A line in
/// the evidence that would read as a heading is escaped, so it can't end
/// the section early. No blank line after it: the caller separates
/// sections.
fn render(f: &FindingInput) -> Vec<String> {
    let mut out = vec![format!("## {}", f.title)];
    if let Some(s) = f.severity {
        out.push(format!("severity: {}", s.as_str()));
    }
    if !f.control.is_empty() {
        out.push(format!("control: {}", f.control));
    }
    if let Some(t) = &f.technique {
        out.push(format!("technique: [[{t}]]"));
    }
    if let Some(s) = &f.source {
        out.push(format!("source: {s}"));
    }
    if !f.evidence.is_empty() {
        out.push(String::new());
        let mut code = CodeBlocks::default();
        for line in f.evidence.lines() {
            let heading = !code.in_code(line) && markdown::heading(line.trim_start()).is_some();
            out.push(if heading { format!("\\{}", line.trim_start()) } else { line.to_string() });
        }
    }
    out
}

fn read_doc(vault: &Vault, path: &str) -> Result<Option<String>> {
    match vault.read_note(path) {
        Ok(d) => Ok(Some(d)),
        Err(AppError::NotFound(_)) => Ok(None),
        Err(e) => Err(e),
    }
}

/// The box's findings (none if it has no findings.md yet).
pub fn read(vault: &Vault, box_name: &str) -> Result<Vec<ReportFinding>> {
    Ok(read_doc(vault, &boxes::findings_path(box_name))?.map(|d| parse(&d)).unwrap_or_default())
}

/// Add a finding (`index` None) or replace finding `index`.
pub fn save(vault: &Vault, box_name: &str, index: Option<usize>, input: &FindingInput) -> Result<()> {
    let name = boxes::get(vault, box_name)?.meta.name;
    let input = clean(input)?;
    let path = boxes::findings_path(&name);
    let Some(doc) = read_doc(vault, &path)? else {
        if index.is_some() {
            return Err(AppError::NotFound(format!("finding in {path}")));
        }
        let doc = format!("# {name} · Findings\n\n{}\n", render(&input).join("\n"));
        return vault.create_file(&path, &doc);
    };
    let edit = match index {
        Some(i) => {
            let f = parse(&doc).into_iter().nth(i).ok_or_else(|| AppError::NotFound(format!("finding {i} in {path}")))?;
            let mut lines = render(&input);
            if f.lines.end < doc.lines().count() {
                lines.push(String::new()); // keep the next section apart
            }
            (f.lines, lines)
        }
        None => {
            // After the last line, with a blank line between sections. A
            // code block left open by hand is closed first, or the new
            // finding would be swallowed by it.
            let n = doc.lines().count();
            let mut code = CodeBlocks::default();
            for l in doc.lines() {
                code.in_code(l);
            }
            let mut lines: Vec<String> = code.closer().into_iter().collect();
            if !lines.is_empty() || doc.lines().last().is_some_and(|l| !l.trim().is_empty()) {
                lines.push(String::new());
            }
            lines.extend(render(&input));
            (n..n, lines)
        }
    };
    vault.write_note(&path, &splice_lines(&doc, vec![edit]))
}

/// Remove finding `index` (its section only).
pub fn delete(vault: &Vault, box_name: &str, index: usize) -> Result<()> {
    let name = boxes::get(vault, box_name)?.meta.name;
    let path = boxes::findings_path(&name);
    let doc = read_doc(vault, &path)?.ok_or_else(|| AppError::NotFound(path.clone()))?;
    let f = parse(&doc).into_iter().nth(index).ok_or_else(|| AppError::NotFound(format!("finding {index} in {path}")))?;
    vault.write_note(&path, &splice_lines(&doc, vec![(f.lines, Vec::new())]))
}
