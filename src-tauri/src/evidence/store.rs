//! Previewing and adding evidence on a box (docs/features.md#tool-output-as-evidence): the only part of
//! the feature that touches the vault.

use serde::{Deserialize, Serialize};

use crate::boxes::{self, BoxPatch, BoxView};
use crate::clock::Moment;
use crate::error::{AppError, Result};
use crate::markdown::inline_code;
use crate::text::sanitize;
use crate::vault::{Vault, MAX_NOTE_BYTES};
use crate::{services, validate};

use super::dns::{self, HostSuggestions};
use super::note::{link_into, note_doc};

/// Lines of output shown in the preview.
const HEAD_LINES: usize = 30;
/// Characters per preview line; the note keeps whole lines.
const HEAD_LINE_CHARS: usize = 300;
/// Room for the note's heading and source line.
const NOTE_OVERHEAD: usize = 1024;

/// Where the output came from, written into the note and the timeline.
pub enum Source<'a> {
    Pasted,
    Inbox(&'a str),
}

impl Source<'_> {
    fn label(&self) -> String {
        match self {
            Self::Pasted => "pasted output".into(),
            // The file name is the VM's choice: a code span keeps it literal.
            Self::Inbox(file) => format!("inbox file {}", inline_code(file)),
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidencePreview {
    pub lines: usize,
    pub bytes: usize,
    /// The first lines, cleaned, to show as plain text.
    pub head: String,
    /// `"dig"` when the output carries dig's banner; the UI's default tool.
    pub tool_hint: Option<String>,
    pub suggestions: HostSuggestions,
}

/// What the user chose in the preview.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceInput {
    pub tool: String,
    /// A service note of this box; `None` for the box note.
    #[serde(default)]
    pub target: Option<String>,
    /// The suggested domain, if ticked.
    #[serde(default)]
    pub domain: Option<String>,
    /// The suggested hosts that were ticked.
    #[serde(default)]
    pub hosts: Vec<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceResult {
    /// The new note under scans/.
    pub note: String,
    /// The note that links to it.
    pub target: String,
    pub hosts_added: usize,
    pub domain_set: bool,
}

/// Cleaned output, or why it can't be evidence.
fn clean(raw: &str) -> Result<String> {
    if raw.len() + NOTE_OVERHEAD > MAX_NOTE_BYTES as usize {
        return Err(AppError::Rejected(format!("output is larger than {} MB, too big for one note", MAX_NOTE_BYTES >> 20)));
    }
    let text = sanitize(raw);
    let text = text.trim_matches('\n').trim_end();
    if text.trim().is_empty() {
        return Err(AppError::Rejected("nothing to add: the output is empty".into()));
    }
    Ok(text.to_string())
}

fn suggestions(bx: &BoxView, text: &str) -> HostSuggestions {
    dns::suggest(text, bx.meta.domain.as_deref(), &bx.meta.hosts)
}

pub fn preview(vault: &Vault, box_name: &str, raw: &str) -> Result<EvidencePreview> {
    let bx = boxes::get(vault, box_name)?;
    let text = clean(raw)?;
    let head = text.lines().take(HEAD_LINES).map(|l| l.chars().take(HEAD_LINE_CHARS).collect::<String>()).collect::<Vec<_>>().join("\n");
    Ok(EvidencePreview {
        lines: text.lines().count(),
        bytes: text.len(),
        head,
        tool_hint: text.contains("<<>> DiG").then(|| "dig".into()),
        suggestions: suggestions(&bx, &text),
    })
}

/// The box note, or one of the box's service notes: nothing else.
fn target_path(vault: &Vault, bx: &BoxView, target: Option<&str>) -> Result<String> {
    match target {
        None => Ok(bx.notes.clone()),
        Some(t) => services::list(vault, &bx.meta.name)
            .into_iter()
            .find(|s| s.path == t)
            .map(|s| s.path)
            .ok_or_else(|| AppError::Rejected(format!("{t} is not a service note of {}", bx.meta.name))),
    }
}

/// The box patch for the ticked names, which must be ones `suggest` offered
/// for this same text (Rust re-derives them; the UI's list isn't trusted).
fn host_patch(bx: &BoxView, offered: &HostSuggestions, input: &EvidenceInput) -> Result<Option<BoxPatch>> {
    let domain = match input.domain.as_deref().filter(|d| !d.trim().is_empty()) {
        Some(d) if offered.domain.as_deref() == validate::hostname(d).ok().as_deref() => offered.domain.clone(),
        Some(d) => return Err(AppError::Rejected(format!("{d:?} wasn't offered as the domain"))),
        None => None,
    };
    let mut hosts = bx.meta.hosts.clone();
    for h in &input.hosts {
        let h = validate::hostname(h).ok().filter(|h| offered.hosts.contains(h));
        let Some(h) = h else { return Err(AppError::Rejected("a host that wasn't offered was ticked".into())) };
        if !hosts.contains(&h) {
            hosts.push(h);
        }
    }
    if domain.is_none() && hosts.len() == bx.meta.hosts.len() {
        return Ok(None);
    }
    let hosts = (hosts.len() != bx.meta.hosts.len()).then_some(hosts);
    Ok(Some(BoxPatch { domain, hosts, ..Default::default() }))
}

/// Store `raw` as evidence: its own note under scans/, a link in the target
/// note, any ticked hosts, and a timeline entry. Everything is checked before
/// the first write.
pub fn add(vault: &Vault, box_name: &str, raw: &str, source: Source, input: &EvidenceInput) -> Result<EvidenceResult> {
    let bx = boxes::get(vault, box_name)?;
    let tool = validate::tool_name(&input.tool)?;
    let target = target_path(vault, &bx, input.target.as_deref())?;
    let text = clean(raw)?;
    let patch = host_patch(&bx, &suggestions(&bx, &text), input)?;
    let stamp = Moment::now();
    let doc = note_doc(&tool, &stamp.minute(), &source.label(), &text);
    if doc.len() > MAX_NOTE_BYTES as usize {
        return Err(AppError::Rejected(format!("output is larger than {} MB, too big for one note", MAX_NOTE_BYTES >> 20)));
    }

    let name = bx.meta.name.clone();
    let added: Vec<String> = patch
        .as_ref()
        .and_then(|p| p.hosts.as_ref())
        .map(|h| h.iter().filter(|x| !bx.meta.hosts.contains(x)).cloned().collect())
        .unwrap_or_default();
    let domain_set = patch.as_ref().and_then(|p| p.domain.clone());
    // The box patch goes first: it rewrites box.md, which may be the target.
    let bx = match patch {
        Some(p) => boxes::update(vault, &name, p)?,
        None => bx,
    };
    let note = boxes::save_scan_note(vault, &name, &stamp, &tool, &doc)?;
    let link = |p: &str| format!("[[{}]]", p.trim_end_matches(".md"));
    let line = format!("- {} · {tool}: {}", stamp.minute(), link(&note));
    vault.write_note(&target, &link_into(&vault.read_note(&target)?, &line))?;

    let mut entry = format!(
        "Added {tool} output ({} lines, {}) to {}: {}.",
        text.lines().count(),
        source.label(),
        link(&target),
        link(&note)
    );
    if let Some(d) = &domain_set {
        entry.push_str(&format!(" Domain set to {d}."));
    }
    if !added.is_empty() {
        entry.push_str(&format!(" Added hosts: {}.", added.join(", ")));
    }
    boxes::append(vault, &bx.timeline, &name, &boxes::entry(bx.meta.phase, "evidence", &entry))?;
    Ok(EvidenceResult { note, target, hosts_added: added.len(), domain_set: domain_set.is_some() })
}
