use tauri::State;

use crate::AppState;
use crate::commands;
use crate::db::config_repo;
use crate::error::AppResult;
use crate::models::ConfigEmpresa;

#[tauri::command]
pub fn get_config(state: State<'_, AppState>) -> AppResult<ConfigEmpresa> {
    config_repo::obtener(&state.pool)
}

#[tauri::command]
pub fn set_config(state: State<'_, AppState>, config: ConfigEmpresa) -> AppResult<ConfigEmpresa> {
    commands::requerir_admin(&state)?;
    config_repo::guardar(&state.pool, &config)
}
