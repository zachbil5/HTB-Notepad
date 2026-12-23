//! Playbook guide commands, starter files and opening references.

use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

use crate::boxes;
use crate::error::{AppError, Result};
use crate::playbook::{self, Guide, Lessons, StepState};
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

/// Record that the next hint rung of a step was revealed (docs/features.md#hint-ladder).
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

/// The getting-started checklist shown on the Welcome page.
#[tauri::command]
pub async fn getting_started(state: State<'_, AppState>) -> Result<Vec<crate::getting_started::Check>> {
    let vault = state.current()?;
    Ok(crate::getting_started::checklist(&vault))
}

/// Replace Welcome.md with the latest version (the old one goes to .trash);
/// false when it was already the latest.
#[tauri::command]
pub async fn refresh_welcome(state: State<'_, AppState>) -> Result<bool> {
    state.mutate(starter::refresh_welcome)
}

/// Add the starter hints to your existing playbooks; returns how many steps got them.
#[tauri::command]
pub async fn add_starter_hints(state: State<'_, AppState>) -> Result<usize> {
    state.mutate(playbook::add_starter_hints)
}

/// The lessons under "Playbook changes" in a box's retrospective, and the
/// playbooks they can go into (docs/features.md#lessons-into-playbooks).
#[tauri::command]
pub async fn retro_lessons(state: State<'_, AppState>, name: String) -> Result<Lessons> {
    let vault = state.current()?;
    playbook::lessons(&vault, &name)
}

/// Add one retrospective lesson to a playbook, as a new step or (with
/// `step`) a hint on that step; returns the playbook's title.
#[tauri::command]
pub async fn promote_lesson(
    state: State<'_, AppState>,
    name: String,
    text: String,
    playbook: String,
    step: Option<String>,
) -> Result<String> {
    state.mutate(|v| playbook::promote(v, &name, &text, &playbook, step.as_deref()))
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
