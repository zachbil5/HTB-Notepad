//! Technique mappings (docs/features.md#technique-mappings): a technique note can say which audit
//! finding it represents with `finding:`, `control:` and `severity:` in its
//! frontmatter. A box's Findings view offers these as one-click suggestions.
//! Not here: a box's own report (report.rs).

use crate::error::{AppError, Result};
use crate::frontmatter::{self, Frontmatter, Value};
use crate::text;
use crate::vault::{Vault, TECHNIQUES_DIR};

use super::{Severity, MAX_CONTROL_CHARS, MAX_TITLE_CHARS};

/// What a technique note says it represents. An empty `finding` means it
/// isn't mapped yet.
#[derive(Debug, Default, PartialEq)]
pub struct Mapping {
    pub finding: String,
    pub control: String,
    pub severity: Option<Severity>,
}

pub fn read(vault: &Vault, path: &str) -> Mapping {
    let Ok(doc) = vault.read_note(path) else { return Mapping::default() };
    let Ok((Some(fm), _)) = frontmatter::split(&doc) else { return Mapping::default() };
    Mapping {
        finding: text::one_line(fm.text("finding"), MAX_TITLE_CHARS),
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
    if ok {
        Ok(())
    } else {
        Err(AppError::Rejected(format!("{path}: not a technique note")))
    }
}

/// Set (or with an empty finding, clear) a technique's mapping. Only the
/// three fields change; the rest of the note is kept as it is.
pub fn set(vault: &Vault, path: &str, finding: &str, control: &str, severity: Option<Severity>) -> Result<()> {
    check_technique(path)?;
    let finding = text::collapse_whitespace(&text::one_line(finding, MAX_TITLE_CHARS));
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
