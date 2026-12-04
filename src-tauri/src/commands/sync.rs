use tauri::State;

use crate::AppState;
use crate::db::sync_repo;
use crate::error::AppResult;
use crate::models::{SyncQueueItem, SyncStatus};

#[tauri::command]
pub fn get_sync_status(state: State<'_, AppState>) -> AppResult<SyncStatus> {
    sync_repo::status(&state.pool)
}

#[tauri::command]
pub fn listar_cola(
    state: State<'_, AppState>,
    status: Option<String>,
) -> AppResult<Vec<SyncQueueItem>> {
    sync_repo::listar_cola(&state.pool, status.as_deref())
}

#[tauri::command]
pub fn retry_failed(state: State<'_, AppState>) -> AppResult<usize> {
    sync_repo::reintentar_fallidos(&state.pool)
}

/// Aún no hay API remota configurada: devuelve el estado actual de la cola.
/// Cuando exista servidor, aquí se disparará el worker de sincronización.
#[tauri::command]
pub fn sync_now(state: State<'_, AppState>) -> AppResult<SyncStatus> {
    sync_repo::status(&state.pool)
}
