//! The retrospective note, created once when a box enters the Retro phase
//! and pre-filled with its numbers (DESIGN §5.4).

use crate::clock;
use crate::error::Result;
use crate::starter;
use crate::vault::Vault;

use super::model::{paths, BoxMeta};

const RETRO_TEMPLATE_PATH: &str = "templates/retrospective.md";

/// Create retro.md (once) with the box's numbers filled in.
pub(super) fn ensure_retro(vault: &Vault, meta: &BoxMeta) -> Result<bool> {
    let p = paths(&meta.name);
    if vault.file_exists(&p.retro) {
        return Ok(false);
    }
    let timeline = vault.read_note(&p.timeline).unwrap_or_default();
    let count = |kind: &str| timeline.lines().filter(|l| l.starts_with("### ") && l.ends_with(&format!("· {kind}"))).count();
    let since = |t: &Option<String>| match (&meta.created, t) {
        (Some(c), Some(t)) => clock::elapsed(c, t).unwrap_or_else(|| "—".into()),
        (_, Some(_)) => "—".into(),
        _ => "not yet".into(),
    };
    let services: Vec<String> =
        crate::services::list(vault, &meta.name).iter().map(|s| format!("{}/{} {}", s.port, s.proto, s.service)).collect();
    let started = meta.created.as_deref().and_then(|c| c.get(..10)).unwrap_or("—");
    let template = vault.read_note(RETRO_TEMPLATE_PATH).unwrap_or_else(|_| starter::RETROSPECTIVE.to_string());
    let doc = template
        .replace("{{NAME}}", &meta.name)
        .replace("{{STARTED}}", started)
        .replace("{{USER_TIME}}", &since(&meta.user_owned))
        .replace("{{ROOT_TIME}}", &since(&meta.root_owned))
        .replace("{{FINDINGS}}", &count("finding").to_string())
        .replace("{{DEAD_ENDS}}", &count("dead end").to_string())
        .replace("{{SERVICES}}", &if services.is_empty() { "none imported".to_string() } else { services.join(", ") });
    vault.create_file(&p.retro, &doc)?;
    Ok(true)
}
