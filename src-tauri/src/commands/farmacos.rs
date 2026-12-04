use tauri::State;

use crate::AppState;
use crate::commands;
use crate::db::farmacos_repo;
use crate::error::AppResult;
use crate::models::{Farmaco, FarmacoInput};

#[tauri::command]
pub fn listar_farmacos(
    state: State<'_, AppState>,
    busqueda: Option<String>,
    solo_activos: Option<bool>,
) -> AppResult<Vec<Farmaco>> {
    farmacos_repo::listar(
        &state.pool,
        busqueda.as_deref(),
        solo_activos.unwrap_or(true),
    )
}

#[tauri::command]
pub fn crear_farmaco(state: State<'_, AppState>, input: FarmacoInput) -> AppResult<Farmaco> {
    commands::requerir_admin(&state)?;
    farmacos_repo::crear(&state.pool, &input)
}

#[tauri::command]
pub fn actualizar_farmaco(
    state: State<'_, AppState>,
    id: i64,
    input: FarmacoInput,
) -> AppResult<Farmaco> {
    commands::requerir_admin(&state)?;
    farmacos_repo::actualizar(&state.pool, id, &input)
}
