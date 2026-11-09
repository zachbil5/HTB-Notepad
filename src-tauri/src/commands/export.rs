//! Writeup export: preview, then save through a native Save dialog.

use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

use crate::error::{AppError, Result};
use crate::export::{self, ExportOptions, ExportPreview};

use super::state::{display_path, AppState};

#[tauri::command]
pub async fn export_preview(state: State<'_, AppState>, name: String, options: ExportOptions) -> Result<ExportPreview> {
    let vault = state.current()?;
    export::build(&vault, &name, options)
}

/// Build the redacted writeup and save it where the user picks (native
/// Save dialog in Rust; the webview has no file-write access).
#[tauri::command]
pub async fn export_save(app: AppHandle, state: State<'_, AppState>, name: String, options: ExportOptions) -> Result<Option<String>> {
    let vault = state.current()?;
    let preview = export::build(&vault, &name, options)?;
    let handle = app.clone();
    let file_name = preview.file_name.clone();
    let picked = tauri::async_runtime::spawn_blocking(move || {
        handle
            .dialog()
            .file()
            .set_title("Save writeup")
            .set_file_name(&file_name)
            .add_filter("Markdown", &["md"])
            .blocking_save_file()
    })
    .await
    .map_err(|e| AppError::Other(e.to_string()))?;
    let Some(target) = picked else { return Ok(None) };
    let mut path = target.into_path().map_err(|e| AppError::Other(e.to_string()))?;
    if !path.extension().is_some_and(|e| e.eq_ignore_ascii_case("md")) {
        path.set_extension("md");
    }
    crate::vault::atomic_write(&path, preview.text.as_bytes())?;
    Ok(Some(display_path(&path)))
}
