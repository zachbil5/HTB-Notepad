//! The findings lens (docs/features.md#findings): each box's report of audit
//! findings, kept in its own `findings.md` (report.rs), plus suggestions to
//! add to it from what you already recorded: leads in the timeline, steps
//! you marked found, and techniques you linked whose notes say which
//! finding they are (mapping.rs). `box_findings` is pure apart from reading
//! notes; the link index's answers are passed in.
//!
//! - `report`: findings.md, read and edited one section at a time
//! - `mapping`: a technique note's `finding:` / `control:` / `severity:`

mod mapping;
mod report;
#[cfg(test)]
mod tests;

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::boxes;
use crate::error::Result;
use crate::index::TechniqueUsage;
use crate::playbook;
use crate::text;
use crate::vault::Vault;

pub use mapping::set as set_mapping;
pub use report::{delete, read as read_report, save, FindingInput, ReportFinding};

const MAX_TITLE_CHARS: usize = 120;
const MAX_CONTROL_CHARS: usize = 60;
/// Leads offered at once, newest first.
const MAX_LEAD_SUGGESTIONS: usize = 10;

/// Most severe first, as a report lists them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Critical,
    High,
    Medium,
    Low,
    Info,
}

impl Severity {
    #[allow(dead_code)] // the schema contract test checks the UI's list
    pub const ALL: &'static [Self] = &[Self::Critical, Self::High, Self::Medium, Self::Low, Self::Info];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Critical => "critical",
            Self::High => "high",
            Self::Medium => "medium",
            Self::Low => "low",
            Self::Info => "info",
        }
    }

    fn parse(s: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|v| v.as_str().eq_ignore_ascii_case(s.trim()))
    }

    fn label(s: Option<Self>) -> &'static str {
        match s {
            Some(Self::Critical) => "Critical",
            Some(Self::High) => "High",
            Some(Self::Medium) => "Medium",
            Some(Self::Low) => "Low",
            Some(Self::Info) => "Info",
            None => "Unrated",
        }
    }
}

/// Something already recorded that could become a finding; adding it opens
/// the form prefilled with these fields.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Suggestion {
    /// "technique", "lead" or "step".
    pub kind: &'static str,
    pub title: String,
    pub severity: Option<Severity>,
    pub control: String,
    pub technique: Option<String>,
    pub source: Option<String>,
    pub evidence: String,
    /// Where it comes from, for the list ("enum · 2026-11-14 10:05").
    pub context: String,
}

/// A technique this box linked that doesn't say which finding it is yet.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Unmapped {
    pub path: String,
    pub title: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BoxFindings {
    pub name: String,
    /// The box's findings.md.
    pub path: String,
    /// In file order (the order you wrote them).
    pub findings: Vec<ReportFinding>,
    pub suggestions: Vec<Suggestion>,
    pub unmapped: Vec<Unmapped>,
    /// Technique names this box links to, for the form's technique field.
    pub techniques: Vec<String>,
    /// The report as markdown, most severe first, ready to paste.
    pub markdown: String,
}

fn stem(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path).trim_end_matches(".md")
}

/// The report, most severe first (unrated last): title, severity, control,
/// technique and your evidence.
fn report_markdown(name: &str, findings: &[ReportFinding]) -> String {
    let mut out = format!("# {name} · Findings\n\n");
    if findings.is_empty() {
        out.push_str("No findings yet.\n");
        return out;
    }
    let mut sorted: Vec<&ReportFinding> = findings.iter().collect();
    sorted.sort_by_key(|f| (f.severity.is_none(), f.severity));
    for (i, f) in sorted.iter().enumerate() {
        out.push_str(&format!("{}. **{}** ({})\n", i + 1, f.title, Severity::label(f.severity)));
        if !f.control.is_empty() {
            out.push_str(&format!("   - Control: {}\n", f.control));
        }
        if let Some(t) = &f.technique {
            out.push_str(&format!("   - Technique: {t}\n"));
        }
        if !f.evidence.is_empty() {
            out.push('\n');
            for line in f.evidence.lines() {
                out.push_str(&if line.is_empty() { "\n".to_string() } else { format!("   {line}\n") });
            }
        }
        out.push('\n');
    }
    out.truncate(out.trim_end().len());
    out.push('\n');
    out
}

/// Box `name`'s report and what could go in it. `techniques` is the link
/// index's technique usage.
pub fn box_findings(vault: &Vault, name: &str, techniques: &[TechniqueUsage]) -> Result<BoxFindings> {
    let bx = boxes::get(vault, name)?;
    let name = bx.meta.name.clone();
    let findings = report::read(vault, &name)?;
    let used_sources: BTreeSet<&str> = findings.iter().filter_map(|f| f.source.as_deref()).collect();
    let used_techniques: BTreeSet<String> = findings.iter().filter_map(|f| f.technique.as_deref()).map(str::to_lowercase).collect();

    let linked: Vec<&TechniqueUsage> = techniques.iter().filter(|t| t.boxes.contains(&name)).collect();
    let mut suggestions = Vec::new();
    let mut unmapped = Vec::new();
    for t in &linked {
        let m = mapping::read(vault, &t.path);
        if m.finding.is_empty() {
            unmapped.push(Unmapped { path: t.path.clone(), title: t.title.clone() });
        } else if !used_techniques.contains(&stem(&t.path).to_lowercase()) {
            suggestions.push(Suggestion {
                kind: "technique",
                title: m.finding,
                severity: m.severity,
                control: m.control,
                technique: Some(stem(&t.path).to_string()),
                source: None,
                evidence: String::new(),
                context: format!("technique {}", t.title),
            });
        }
    }

    // Leads, newest first.
    let timeline = vault.read_note(&bx.timeline).unwrap_or_default();
    for e in boxes::timeline_entries(&timeline).into_iter().rev().filter(|e| boxes::is_lead(&e.kind)) {
        if suggestions.iter().filter(|s| s.kind == "lead").count() >= MAX_LEAD_SUGGESTIONS {
            break;
        }
        let source = format!("lead {}", e.time);
        if used_sources.contains(source.as_str()) || e.text.is_empty() {
            continue;
        }
        // The first line is the title; the rest (if any) is the evidence.
        let (first, rest) = e.text.trim_start().split_once('\n').unwrap_or((&e.text, ""));
        suggestions.push(Suggestion {
            kind: "lead",
            title: text::one_line(first.trim_start_matches(['#', '-', '*', ' ']), MAX_TITLE_CHARS),
            severity: None,
            control: String::new(),
            technique: None,
            source: Some(source),
            evidence: rest.trim().to_string(),
            context: format!("lead · {} · {}", e.phase, e.time),
        });
    }

    // Steps marked found, in box.md and the service notes.
    let notes: Vec<String> = std::iter::once(bx.notes.clone()).chain(bx.services.iter().map(|s| s.path.clone())).collect();
    for s in playbook::found_steps(vault, &notes) {
        let source = format!("step {}", s.key);
        if used_sources.contains(source.as_str()) {
            continue;
        }
        suggestions.push(Suggestion {
            kind: "step",
            title: String::new(),
            severity: None,
            control: String::new(),
            technique: None,
            source: Some(source),
            evidence: format!("Found while working through {}: {}", s.playbook, s.ask),
            context: format!("step found · {}", s.playbook),
        });
    }

    unmapped.sort_by(|a, b| a.title.cmp(&b.title));
    let markdown = report_markdown(&name, &findings);
    Ok(BoxFindings {
        path: boxes::findings_path(&name),
        techniques: linked.iter().map(|t| stem(&t.path).to_string()).collect(),
        name,
        findings,
        suggestions,
        unmapped,
        markdown,
    })
}
