//! Services: scan import (pasted output and the VM shared-folder inbox,
//! docs/security.md#shared-folder-inbox) and adding one by hand (docs/features.md#adding-a-service-by-hand).

use serde::Serialize;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

use crate::boxes::ServiceSummary;
use crate::config;
use crate::error::{AppError, Result};
use crate::inbox::{Inbox, InboxFile};
use crate::scan::{self, ScanPreview};
use crate::services::{self, ImportResult};

use super::state::{display_path, vault_root, AppState};

#[tauri::command]
pub async fn preview_scan(text: String) -> Result<ScanPreview> {
    scan::parse(&text)
}

#[tauri::command]
pub async fn import_scan(state: State<'_, AppState>, name: String, text: String) -> Result<ImportResult> {
    state.mutate(|v| services::import(v, &name, &text, "pasted output"))
}

/// Add a service note by hand, without a scan.
#[tauri::command]
pub async fn add_service(state: State<'_, AppState>, name: String, port: u16, proto: String, service: String) -> Result<ServiceSummary> {
    state.mutate(|v| services::add(v, &name, port, &proto, &service))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InboxStatus {
    pub(super) path: Option<String>,
    pub(super) files: Vec<InboxFile>,
    pub(super) error: Option<String>,
}

pub(super) fn open_inbox(app: &AppHandle, state: &AppState) -> Result<Inbox> {
    let path = config::load(app).inbox.ok_or_else(|| AppError::Rejected("no inbox folder is set".into()))?;
    Inbox::open(&path, vault_root(state).as_deref())
}

fn inbox_status(app: &AppHandle, state: &AppState) -> InboxStatus {
    let Some(path) = config::load(app).inbox else {
        return InboxStatus { path: None, files: Vec::new(), error: None };
    };
    match Inbox::open(&path, vault_root(state).as_deref()).and_then(|i| i.list()) {
        Ok(files) => InboxStatus { path: Some(display_path(&path)), files, error: None },
        Err(e) => InboxStatus { path: Some(display_path(&path)), files: Vec::new(), error: Some(e.to_string()) },
    }
}

#[tauri::command]
pub async fn pick_inbox(app: AppHandle, state: State<'_, AppState>) -> Result<Option<InboxStatus>> {
    let handle = app.clone();
    let picked = tauri::async_runtime::spawn_blocking(move || {
        handle.dialog().file().set_title("Choose the shared-folder inbox (not your vault)").blocking_pick_folder()
    })
    .await
    .map_err(|e| AppError::Other(e.to_string()))?;
    let Some(folder) = picked else { return Ok(None) };
    let path = folder.into_path().map_err(|e| AppError::Other(e.to_string()))?;
    let inbox = Inbox::open(&path, vault_root(&state).as_deref())?;
    let mut cfg = config::load(&app);
    cfg.inbox = Some(inbox.root().to_path_buf());
    config::save(&app, &cfg)?;
    Ok(Some(inbox_status(&app, &state)))
}

#[tauri::command]
pub async fn list_inbox(app: AppHandle, state: State<'_, AppState>) -> Result<InboxStatus> {
    Ok(inbox_status(&app, &state))
}

/// Read an inbox file once and keep it as the snapshot the next import uses
/// (docs/security.md#shared-folder-inbox: what's previewed is exactly what's imported).
pub(super) fn snapshot_inbox(app: &AppHandle, state: &AppState, file: &str) -> Result<String> {
    let text = open_inbox(app, state)?.read(file)?;
    *state.inbox_snapshot.lock().map_err(|_| AppError::Other("state lock poisoned".into()))? = Some((file.to_string(), text.clone()));
    Ok(text)
}

/// The snapshot taken when `file` was previewed, used once.
pub(super) fn take_snapshot(state: &AppState, file: &str) -> Result<String> {
    let snapshot = state.inbox_snapshot.lock().map_err(|_| AppError::Other("state lock poisoned".into()))?.take();
    match snapshot {
        Some((f, text)) if f == file => Ok(text),
        _ => Err(AppError::Rejected("preview the file before importing it".into())),
    }
}

#[tauri::command]
pub async fn preview_inbox(app: AppHandle, state: State<'_, AppState>, file: String) -> Result<ScanPreview> {
    let text = snapshot_inbox(&app, &state, &file)?;
    scan::parse(&text)
}

#[tauri::command]
pub async fn import_inbox(app: AppHandle, state: State<'_, AppState>, name: String, file: String) -> Result<ImportResult> {
    let inbox = open_inbox(&app, &state)?;
    let text = take_snapshot(&state, &file)?;
    let result = state.mutate(|v| services::import(v, &name, &text, &format!("inbox file {file}")))?;
    inbox.remove(&file)?;
    Ok(result)
}
