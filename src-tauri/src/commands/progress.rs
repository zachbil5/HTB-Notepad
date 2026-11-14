//! The Progress view (every box plus technique usage) and one box's usage
//! for the tree's info panel.

use serde::Serialize;
use tauri::State;

use crate::boxes::{self, BoxMeta};
use crate::error::Result;
use crate::index::TechniqueUsage;
use crate::usage::{self, BoxUsage};

use super::state::AppState;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub(super) boxes: Vec<BoxMeta>,
    /// Boxes whose box.md couldn't be read: (name, error).
    pub(super) broken: Vec<(String, String)>,
    pub(super) techniques: Vec<TechniqueUsage>,
}

#[tauri::command]
pub async fn get_progress(state: State<'_, AppState>) -> Result<Progress> {
    let vault = state.current()?;
    let (mut boxes, mut broken) = (Vec::new(), Vec::new());
    for name in boxes::list_names(&vault) {
        match boxes::get(&vault, &name) {
            Ok(b) => boxes.push(b.meta),
            Err(e) => broken.push((name, e.to_string())),
        }
    }
    let techniques = state.with_index(|i| i.technique_usage())?;
    Ok(Progress { boxes, broken, techniques })
}

/// What one box used: techniques, playbooks, services, loot and timeline counts.
#[tauri::command]
pub async fn box_usage(state: State<'_, AppState>, name: String) -> Result<BoxUsage> {
    let vault = state.current()?;
    let techniques = state.with_index(|i| i.technique_usage())?;
    usage::box_usage(&vault, &techniques, &name)
}
