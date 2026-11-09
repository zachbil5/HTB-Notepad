//! The masked loot view.

use tauri::State;

use crate::error::Result;
use crate::loot::{self, Loot, LootView};

use super::state::AppState;

#[tauri::command]
pub async fn get_loot(state: State<'_, AppState>, name: String) -> Result<LootView> {
    let vault = state.current()?;
    loot::get(&vault, &name)
}

#[tauri::command]
pub async fn save_loot(state: State<'_, AppState>, name: String, loot: Loot) -> Result<LootView> {
    state.mutate(|v| loot::save(v, &name, &loot))
}
