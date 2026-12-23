//! The findings lens (docs/features.md#findings): one box's report and
//! suggestions, editing its findings, and mapping a technique note to the
//! finding it represents.

use tauri::State;

use crate::error::Result;
use crate::findings::{self, BoxFindings, FindingInput, Severity};

use super::state::AppState;

#[tauri::command]
pub async fn box_findings(state: State<'_, AppState>, name: String) -> Result<BoxFindings> {
    let vault = state.current()?;
    let techniques = state.with_index(|i| i.technique_usage())?;
    findings::box_findings(&vault, &name, &techniques)
}

/// Add a finding to the box's report (`index` None) or replace one.
#[tauri::command]
pub async fn save_finding(state: State<'_, AppState>, name: String, index: Option<usize>, finding: FindingInput) -> Result<()> {
    state.mutate(|v| findings::save(v, &name, index, &finding))
}

#[tauri::command]
pub async fn delete_finding(state: State<'_, AppState>, name: String, index: usize) -> Result<()> {
    state.mutate(|v| findings::delete(v, &name, index))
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
