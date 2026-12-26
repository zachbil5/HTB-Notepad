//! Other tools' output as evidence (docs/features.md#tool-output-as-evidence): pasted, or from the
//! shared-folder inbox under the same snapshot rule as nmap (docs/security.md#shared-folder-inbox).

use tauri::{AppHandle, State};

use crate::error::Result;
use crate::evidence::{self, EvidenceInput, EvidencePreview, EvidenceResult, Source};

use super::scan::{open_inbox, snapshot_inbox, take_snapshot};
use super::state::AppState;

#[tauri::command]
pub async fn preview_evidence(state: State<'_, AppState>, name: String, text: String) -> Result<EvidencePreview> {
    let vault = state.current()?;
    evidence::preview(&vault, &name, &text)
}

#[tauri::command]
pub async fn add_evidence(state: State<'_, AppState>, name: String, text: String, input: EvidenceInput) -> Result<EvidenceResult> {
    state.mutate(|v| evidence::add(v, &name, &text, Source::Pasted, &input))
}

#[tauri::command]
pub async fn preview_inbox_evidence(app: AppHandle, state: State<'_, AppState>, name: String, file: String) -> Result<EvidencePreview> {
    let text = snapshot_inbox(&app, &state, &file)?;
    let vault = state.current()?;
    evidence::preview(&vault, &name, &text)
}

#[tauri::command]
pub async fn add_inbox_evidence(
    app: AppHandle,
    state: State<'_, AppState>,
    name: String,
    file: String,
    input: EvidenceInput,
) -> Result<EvidenceResult> {
    let inbox = open_inbox(&app, &state)?;
    let text = take_snapshot(&state, &file)?;
    let result = state.mutate(|v| evidence::add(v, &name, &text, Source::Inbox(&file), &input))?;
    inbox.remove(&file)?;
    Ok(result)
}
