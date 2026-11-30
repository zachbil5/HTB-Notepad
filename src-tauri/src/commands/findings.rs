//! The findings lens (DESIGN §5.12): one box's findings, and mapping a
//! technique note to the finding it represents.

use std::collections::BTreeMap;

use tauri::State;

use crate::error::Result;
use crate::findings::{self, BoxFindings, Severity};

use super::state::AppState;

#[tauri::command]
pub async fn box_findings(state: State<'_, AppState>, name: String) -> Result<BoxFindings> {
    let vault = state.current()?;
    let (techniques, links) = state.with_index(|i| {
        let techniques = i.technique_usage()?;
        let mut links = BTreeMap::new();
        for t in techniques.iter().filter(|t| t.boxes.contains(&name)) {
            links.insert(t.path.clone(), i.backlinks(&t.path)?);
        }
        Ok((techniques, links))
    })?;
    findings::box_findings(&vault, &name, &techniques, &links)
}

#[tauri::command]
pub async fn set_finding(
    state: State<'_, AppState>,
    path: String,
    finding: String,
    control: String,
    severity: Option<Severity>,
) -> Result<()> {
    state.mutate(|v| findings::set_mapping(v, &path, &finding, &control, severity))
}
