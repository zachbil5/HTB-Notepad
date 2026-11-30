//! The findings lens (DESIGN §5.12): technique notes can say which audit
//! finding they represent (`finding:`, `control:`, `severity:` in their
//! frontmatter), and each box's Findings view lists the findings of the
//! techniques its notes link to, like a short pentest report, with the box
//! notes that show it. `box_findings` is pure (the link index's answers are
//! passed in); `set_mapping` writes only those three fields. Not here: the
//! link index itself (index/).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::boxes;
use crate::error::{AppError, Result};
use crate::frontmatter::{self, Frontmatter, Value};
use crate::index::{Backlink, TechniqueUsage};
use crate::text;
use crate::vault::{Vault, TECHNIQUES_DIR};

const MAX_FINDING_CHARS: usize = 120;
const MAX_CONTROL_CHARS: usize = 60;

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
}

/// What a technique note says it represents. An empty `finding` means it
/// isn't mapped yet.
#[derive(Debug, Default, PartialEq)]
pub struct Mapping {
    pub finding: String,
    pub control: String,
    pub severity: Option<Severity>,
}

fn read_mapping(vault: &Vault, path: &str) -> Mapping {
    let Ok(doc) = vault.read_note(path) else { return Mapping::default() };
    let Ok((Some(fm), _)) = frontmatter::split(&doc) else { return Mapping::default() };
    Mapping {
        finding: text::one_line(fm.text("finding"), MAX_FINDING_CHARS),
        control: text::one_line(fm.text("control"), MAX_CONTROL_CHARS),
        severity: Severity::parse(fm.text("severity")),
    }
}

/// Only notes directly in `techniques/` carry a mapping.
fn check_technique(path: &str) -> Result<()> {
    let ok = path
        .strip_prefix(TECHNIQUES_DIR)
        .and_then(|p| p.strip_prefix('/'))
        .is_some_and(|name| !name.contains('/') && name.ends_with(".md"));
    if ok { Ok(()) } else { Err(AppError::Rejected(format!("{path}: not a technique note"))) }
}

/// Set (or with an empty finding, clear) a technique's mapping. Only the
/// three fields change; the rest of the note is kept as it is.
pub fn set_mapping(vault: &Vault, path: &str, finding: &str, control: &str, severity: Option<Severity>) -> Result<()> {
    check_technique(path)?;
    let finding = text::collapse_whitespace(&text::one_line(finding, MAX_FINDING_CHARS));
    let (control, severity) = if finding.is_empty() {
        (String::new(), None)
    } else {
        (text::collapse_whitespace(&text::one_line(control, MAX_CONTROL_CHARS)), severity)
    };
    let doc = vault.read_note(path)?;
    let (fm, body) = frontmatter::split(&doc).map_err(|e| AppError::Rejected(format!("{path}: {e}")))?;
    let mut fm = fm.unwrap_or_else(Frontmatter::default);
    fm.set("finding", Value::Scalar(finding));
    fm.set("control", Value::Scalar(control));
    fm.set("severity", Value::Scalar(severity.map(Severity::as_str).unwrap_or_default().to_string()));
    vault.write_note(path, &format!("{}{}", frontmatter::serialize(&fm), body))
}

/// A box note that links to the technique, and the line that does.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Evidence {
    pub path: String,
    pub title: String,
    pub line: String,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Finding {
    pub title: String,
    pub severity: Option<Severity>,
    pub control: String,
    pub technique: String,
    pub technique_path: String,
    pub evidence: Vec<Evidence>,
}

/// A technique this box used that doesn't say which finding it is yet.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Unmapped {
    pub path: String,
    pub title: String,
    pub evidence: Vec<Evidence>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BoxFindings {
    pub name: String,
    /// Most severe first (unrated last), then by title.
    pub findings: Vec<Finding>,
    pub unmapped: Vec<Unmapped>,
    /// The findings as a short markdown report, ready to paste. Names the
    /// notes but never quotes them, so nothing from them (such as loot)
    /// leaves with it.
    pub markdown: String,
}

fn label(s: Option<Severity>) -> &'static str {
    match s {
        Some(Severity::Critical) => "Critical",
        Some(Severity::High) => "High",
        Some(Severity::Medium) => "Medium",
        Some(Severity::Low) => "Low",
        Some(Severity::Info) => "Info",
        None => "Unrated",
    }
}

fn report(name: &str, findings: &[Finding]) -> String {
    let mut out = format!("# {name} · Findings\n\n");
    if findings.is_empty() {
        out.push_str("No findings mapped yet.\n");
        return out;
    }
    for (i, f) in findings.iter().enumerate() {
        out.push_str(&format!("{}. **{}** ({})\n", i + 1, f.title, label(f.severity)));
        if !f.control.is_empty() {
            out.push_str(&format!("   - Control: {}\n", f.control));
        }
        out.push_str(&format!("   - Technique: {}\n", f.technique));
        let seen: Vec<&str> = f.evidence.iter().map(|e| e.title.as_str()).collect();
        if !seen.is_empty() {
            out.push_str(&format!("   - Seen in: {}\n", seen.join(", ")));
        }
    }
    out
}

/// The findings for box `name`, from the techniques its notes link to.
/// `techniques` and `links` (backlinks per technique path) come from the
/// link index.
pub fn box_findings(
    vault: &Vault,
    name: &str,
    techniques: &[TechniqueUsage],
    links: &BTreeMap<String, Vec<Backlink>>,
) -> Result<BoxFindings> {
    let name = boxes::get(vault, name)?.meta.name;
    let mut findings = Vec::new();
    let mut unmapped = Vec::new();
    for t in techniques.iter().filter(|t| t.boxes.contains(&name)) {
        let evidence: Vec<Evidence> = links
            .get(&t.path)
            .into_iter()
            .flatten()
            .filter(|l| l.box_name.as_deref() == Some(name.as_str()))
            .map(|l| Evidence { path: l.path.clone(), title: l.title.clone(), line: l.line.clone() })
            .collect();
        let m = read_mapping(vault, &t.path);
        if m.finding.is_empty() {
            unmapped.push(Unmapped { path: t.path.clone(), title: t.title.clone(), evidence });
        } else {
            findings.push(Finding {
                title: m.finding,
                severity: m.severity,
                control: m.control,
                technique: t.title.clone(),
                technique_path: t.path.clone(),
                evidence,
            });
        }
    }
    // None sorts after every severity.
    findings.sort_by(|a, b| (a.severity.is_none(), a.severity, &a.title).cmp(&(b.severity.is_none(), b.severity, &b.title)));
    unmapped.sort_by(|a, b| a.title.cmp(&b.title));
    let markdown = report(&name, &findings);
    Ok(BoxFindings { name, findings, unmapped, markdown })
}

#[cfg(test)]
mod tests;
