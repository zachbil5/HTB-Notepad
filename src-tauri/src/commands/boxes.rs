//! Box workspace commands.

use tauri::State;

use crate::boxes::{self, BoxPatch, BoxView, LogKind, NewBox};
use crate::error::Result;

use super::state::AppState;

#[tauri::command]
pub async fn create_box(state: State<'_, AppState>, input: NewBox) -> Result<BoxView> {
    state.mutate(|v| boxes::create(v, input))
}

#[tauri::command]
pub async fn get_box(state: State<'_, AppState>, name: String) -> Result<BoxView> {
    let vault = state.current()?;
    boxes::get(&vault, &name)
}

#[tauri::command]
pub async fn update_box(state: State<'_, AppState>, name: String, patch: BoxPatch) -> Result<BoxView> {
    state.mutate(|v| boxes::update(v, &name, patch))
}

#[tauri::command]
pub async fn append_timeline(state: State<'_, AppState>, name: String, kind: LogKind, text: String) -> Result<()> {
    state.mutate(|v| boxes::log(v, &name, kind, &text))
}

/// Move a box to the vault's `.trash/`; returns its new vault-relative path.
#[tauri::command]
pub async fn delete_box(state: State<'_, AppState>, name: String) -> Result<String> {
    state.mutate(|v| boxes::delete(v, &name))
}
