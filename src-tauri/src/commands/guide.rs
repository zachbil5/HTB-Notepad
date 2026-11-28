//! Playbook guide commands, starter files and opening references.

use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

use crate::boxes;
use crate::error::{AppError, Result};
use crate::playbook::{self, Guide, StepState};
use crate::references;
use crate::starter;

use super::state::AppState;

#[tauri::command]
pub async fn get_guide(state: State<'_, AppState>, name: String, path: String) -> Result<Guide> {
    let vault = state.current()?;
    playbook::guide(&vault, &name, &path)
}

#[tauri::command]
pub async fn set_step_state(state: State<'_, AppState>, path: String, key: String, step_state: StepState) -> Result<()> {
    state.mutate(|v| playbook::set_step_state(v, &path, &key, step_state))
}

/// Record that the next hint rung of a step was revealed (DESIGN §5.6).
#[tauri::command]
pub async fn reveal_hint(state: State<'_, AppState>, path: String, key: String, rung: usize) -> Result<()> {
    state.mutate(|v| playbook::reveal_hint(v, &path, &key, rung))
}

#[tauri::command]
pub async fn set_step_command(state: State<'_, AppState>, playbook: String, step: String, cmd: String) -> Result<()> {
    state.mutate(|v| playbook::set_step_command(v, &playbook, &step, &cmd))
}

#[tauri::command]
pub async fn seed_playbooks(state: State<'_, AppState>) -> Result<usize> {
    state.mutate(starter::seed)
}

/// Add the starter hints to your existing playbooks; returns how many steps got them.
#[tauri::command]
pub async fn add_starter_hints(state: State<'_, AppState>) -> Result<usize> {
    state.mutate(playbook::add_starter_hints)
}

/// Open a built-in reference in the system browser. Only URLs from the
/// built-in list can be opened; writeups only for retired boxes.
#[tauri::command]
pub async fn open_reference(app: AppHandle, state: State<'_, AppState>, id: String, name: Option<String>) -> Result<()> {
    let r = references::find(&id).ok_or_else(|| AppError::NotFound(format!("reference {id}")))?;
    if r.retired_only {
        let vault = state.current()?;
        let retired = match name {
            Some(n) => boxes::get(&vault, &n)?.meta.retired,
            None => false,
        };
        if !retired {
            return Err(AppError::Rejected("writeups are only offered for boxes marked retired (HTB rules)".into()));
        }
    }
    app.opener().open_url(r.url, None::<&str>).map_err(|e| AppError::Other(e.to_string()))
}
