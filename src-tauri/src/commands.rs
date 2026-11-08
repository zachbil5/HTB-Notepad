//! IPC surface. Keep it small: every command here is also allowlisted in
//! build.rs, capabilities/main.json and isolation/index.js.

use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use serde::Serialize;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

use crate::boxes::{self, BoxPatch, BoxView, LogKind, NewBox};
use crate::config;
use crate::error::{AppError, Result};
use crate::vault::{Entry, Vault};

#[derive(Default)]
pub struct AppState {
    vault: Mutex<Option<Arc<Vault>>>,
    pub closing: AtomicBool,
}

impl AppState {
    fn current(&self) -> Result<Arc<Vault>> {
        self.vault.lock().map_err(|_| AppError::Other("state lock poisoned".into()))?.clone().ok_or(AppError::NoVault)
    }
}

#[derive(Serialize)]
pub struct VaultInfo {
    name: String,
    scaffolded: bool,
}

fn activate(app: &AppHandle, state: &AppState, path: &Path) -> Result<VaultInfo> {
    let vault = Vault::open(path)?;
    let scaffolded = vault.scaffold_if_empty()?;
    let info = VaultInfo { name: vault.name(), scaffolded };

    let mut cfg = config::load(app);
    cfg.last_vault = Some(vault.root().to_path_buf());
    let _ = config::save(app, &cfg); // not fatal: worst case we ask again next launch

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
        Some(p) if p.is_dir() => activate(&app, &state, &p).map(Some),
        _ => Ok(None),
    }
}

#[tauri::command]
pub async fn list_tree(state: State<'_, AppState>) -> Result<Vec<Entry>> {
    state.current()?.tree()
}

#[tauri::command]
pub async fn read_note(state: State<'_, AppState>, path: String) -> Result<String> {
    state.current()?.read_note(&path)
}

#[tauri::command]
pub async fn write_note(state: State<'_, AppState>, path: String, content: String) -> Result<()> {
    state.current()?.write_note(&path, &content)
}

#[tauri::command]
pub async fn create_note(state: State<'_, AppState>, parent: String, name: String) -> Result<String> {
    state.current()?.create_note(&parent, &name)
}

#[tauri::command]
pub async fn create_folder(state: State<'_, AppState>, parent: String, name: String) -> Result<String> {
    state.current()?.create_folder(&parent, &name)
}

#[tauri::command]
pub async fn create_box(state: State<'_, AppState>, input: NewBox) -> Result<BoxView> {
    let vault = state.current()?;
    boxes::create(&vault, input)
}

#[tauri::command]
pub async fn get_box(state: State<'_, AppState>, name: String) -> Result<BoxView> {
    let vault = state.current()?;
    boxes::get(&vault, &name)
}

#[tauri::command]
pub async fn update_box(state: State<'_, AppState>, name: String, patch: BoxPatch) -> Result<BoxView> {
    let vault = state.current()?;
    boxes::update(&vault, &name, patch)
}

#[tauri::command]
pub async fn append_timeline(state: State<'_, AppState>, name: String, kind: LogKind, text: String) -> Result<()> {
    let vault = state.current()?;
    boxes::log(&vault, &name, kind, &text)
}

/// Called by the frontend once pending edits are flushed.
#[tauri::command]
pub async fn close_window(window: tauri::Window) -> Result<()> {
    window.destroy().map_err(|e| AppError::Other(e.to_string()))
}
