//! Opening a vault and the generic note/folder commands.

use std::path::Path;
use std::sync::Arc;

use serde::Serialize;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

use crate::config;
use crate::error::{AppError, Result};
use crate::entries;
use crate::index::Index;
use crate::starter;
use crate::startup;
use crate::vault::{Entry, Vault};

use super::state::AppState;

#[derive(Serialize)]
pub struct VaultInfo {
    pub(super) name: String,
    pub(super) scaffolded: bool,
}

fn activate(app: &AppHandle, state: &AppState, path: &Path) -> Result<VaultInfo> {
    let vault = Vault::open(path)?;
    let scaffolded = starter::scaffold_if_empty(&vault)?;
    let info = VaultInfo { name: vault.name(), scaffolded };

    let mut cfg = config::load(app);
    cfg.last_vault = Some(vault.root().to_path_buf());
    let _ = config::save(app, &cfg); // not fatal: worst case we ask again next launch

    let index = startup::time("index open", || Index::open(&vault))
        .and_then(|mut i| startup::time("index sync", || i.sync(&vault)).map(|_| i));
    if let Err(e) = &index {
        eprintln!("search index unavailable: {e}");
    }
    *state.index.lock().map_err(|_| AppError::Other("state lock poisoned".into()))? = index.ok();
    *state.vault.lock().map_err(|_| AppError::Other("state lock poisoned".into()))? = Some(Arc::new(vault));
    Ok(info)
}

/// The folder picker runs in Rust, so the webview never needs dialog permissions.
#[tauri::command]
pub async fn pick_vault(app: AppHandle, state: State<'_, AppState>) -> Result<Option<VaultInfo>> {
    let handle = app.clone();
    let picked = tauri::async_runtime::spawn_blocking(move || {
        handle.dialog().file().set_title("Open or create a vault folder").blocking_pick_folder()
    })
    .await
    .map_err(|e| AppError::Other(e.to_string()))?;

    let Some(folder) = picked else { return Ok(None) };
    let path = folder.into_path().map_err(|e| AppError::Other(e.to_string()))?;
    activate(&app, &state, &path).map(Some)
}

#[tauri::command]
pub async fn open_last_vault(app: AppHandle, state: State<'_, AppState>) -> Result<Option<VaultInfo>> {
    match config::load(&app).last_vault {
        Some(p) if p.is_dir() => startup::time("open_last_vault", || activate(&app, &state, &p)).map(Some),
        _ => Ok(None),
    }
}

#[tauri::command]
pub async fn list_tree(state: State<'_, AppState>) -> Result<Vec<Entry>> {
    startup::time("list_tree", || state.current()?.tree())
}

#[tauri::command]
pub async fn read_note(state: State<'_, AppState>, path: String) -> Result<String> {
    state.current()?.read_note(&path)
}

#[tauri::command]
pub async fn write_note(state: State<'_, AppState>, path: String, content: String) -> Result<()> {
    state.mutate(|v| v.write_note(&path, &content))
}

#[tauri::command]
pub async fn create_note(state: State<'_, AppState>, parent: String, name: String) -> Result<String> {
    state.mutate(|v| v.create_note(&parent, &name))
}

#[tauri::command]
pub async fn create_folder(state: State<'_, AppState>, parent: String, name: String) -> Result<String> {
    state.mutate(|v| v.create_folder(&parent, &name))
}

/// Move a note or folder to the vault's `.trash/`; returns its new path.
#[tauri::command]
pub async fn delete_entry(state: State<'_, AppState>, path: String) -> Result<String> {
    state.mutate(|v| entries::delete(v, &path))
}

/// Called by the frontend once pending edits are flushed.
#[tauri::command]
pub async fn close_window(window: tauri::Window) -> Result<()> {
    window.destroy().map_err(|e| AppError::Other(e.to_string()))
}
