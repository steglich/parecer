use tauri::State;

use crate::db::{cache_repo, history_repo};
use crate::error::AppError;
use crate::models::{HistoryItem, ResearchResult};
use crate::state::AppState;

#[tauri::command]
pub async fn list_history(state: State<'_, AppState>, limit: u32) -> Result<Vec<HistoryItem>, AppError> {
    let conn = state.db.lock().unwrap();
    history_repo::list(&conn, limit)
}

#[tauri::command]
pub async fn get_history_item(state: State<'_, AppState>, id: i64) -> Result<ResearchResult, AppError> {
    let conn = state.db.lock().unwrap();
    history_repo::get(&conn, id)?.ok_or_else(|| AppError::new("not_found", "Item não encontrado."))
}

#[tauri::command]
pub async fn clear_local_data(state: State<'_, AppState>) -> Result<(), AppError> {
    let conn = state.db.lock().unwrap();
    cache_repo::clear(&conn)?;
    history_repo::clear(&conn)?;
    Ok(())
}
