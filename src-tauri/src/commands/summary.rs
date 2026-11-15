//! The Summary view (vault-wide stats) and one box's usage for the tree's
//! info panel.

use tauri::State;

use crate::error::Result;
use crate::summary::{self, Summary};
use crate::usage::{self, BoxUsage};

use super::state::AppState;

/// Every box rolled up: owned counts and times, breakdowns, techniques,
/// playbooks, services, loot and timeline totals.
#[tauri::command]
pub async fn vault_summary(state: State<'_, AppState>) -> Result<Summary> {
    let vault = state.current()?;
    let techniques = state.with_index(|i| i.technique_usage())?;
    Ok(summary::vault_summary(&vault, &techniques))
}

/// What one box used: techniques, playbooks, services, loot and timeline counts.
#[tauri::command]
pub async fn box_usage(state: State<'_, AppState>, name: String) -> Result<BoxUsage> {
    let vault = state.current()?;
    let techniques = state.with_index(|i| i.technique_usage())?;
    usage::box_usage(&vault, &techniques, &name)
}
