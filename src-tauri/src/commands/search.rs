//! Full-text search and wikilinks.

use tauri::State;

use crate::error::{AppError, Result};
use crate::index::{Backlink, SearchHit};

use super::state::AppState;

#[tauri::command]
pub async fn search(state: State<'_, AppState>, query: String) -> Result<Vec<SearchHit>> {
    if query.len() > 500 {
        return Err(AppError::Rejected("search text is too long".into()));
    }
    state.with_index(|i| i.search(&query, 30))
}

#[tauri::command]
pub async fn backlinks(state: State<'_, AppState>, path: String) -> Result<Vec<Backlink>> {
    state.with_index(|i| i.backlinks(&path))
}

#[tauri::command]
pub async fn resolve_link(state: State<'_, AppState>, target: String) -> Result<Option<String>> {
    if target.len() > 300 {
        return Ok(None);
    }
    state.with_index(|i| i.resolve(&target))
}
