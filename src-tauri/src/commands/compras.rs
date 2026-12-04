use tauri::State;

use crate::AppState;
use crate::commands;
use crate::db::compras_repo;
use crate::error::AppResult;
use crate::models::{Compra, CompraDetalle, CompraInput};

#[tauri::command]
pub fn registrar_compra(
    state: State<'_, AppState>,
    input: CompraInput,
) -> AppResult<CompraDetalle> {
    let usuario = commands::requerir_sesion(&state)?;
    compras_repo::registrar_compra(&state.pool, &input, Some(usuario.id))
}

#[tauri::command]
pub fn listar_compras(state: State<'_, AppState>, limite: Option<i64>) -> AppResult<Vec<Compra>> {
    compras_repo::listar_compras(&state.pool, limite.unwrap_or(50))
}

#[tauri::command]
pub fn obtener_compra(state: State<'_, AppState>, id: i64) -> AppResult<CompraDetalle> {
    compras_repo::obtener_compra(&state.pool, id)
}
