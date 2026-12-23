//! Recall drill commands (docs/features.md#recall-drills). Today's date comes from the clock
//! here, so the feature functions stay testable with any date.

use tauri::State;

use crate::clock;
use crate::drills::{self, Card, Drill, Grade, Graded};
use crate::error::Result;

use super::state::AppState;

#[tauri::command]
pub async fn drill_overview(state: State<'_, AppState>) -> Result<Drill> {
    let vault = state.current()?;
    Ok(drills::overview(&vault, &clock::today()))
}

#[tauri::command]
pub async fn drill_session(state: State<'_, AppState>, deck: String) -> Result<Vec<Card>> {
    let vault = state.current()?;
    drills::session(&vault, &deck, &clock::today())
}

#[tauri::command]
pub async fn grade_card(state: State<'_, AppState>, id: String, grade: Grade) -> Result<Graded> {
    state.mutate(|v| drills::grade(v, &id, grade, &clock::today()))
}
