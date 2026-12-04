use tauri::State;

use crate::AppState;
use crate::commands;
use crate::db::caja_repo;
use crate::error::AppResult;
use crate::models::{AbrirCajaInput, CajaSesion, CajaSesionDetalle, MovimientoCajaInput};

#[tauri::command]
pub fn abrir_caja(state: State<'_, AppState>, input: AbrirCajaInput) -> AppResult<CajaSesion> {
    let usuario = commands::requerir_sesion(&state)?;
    caja_repo::abrir(&state.pool, &input, Some(usuario.id))
}

#[tauri::command]
pub fn obtener_caja_abierta(state: State<'_, AppState>) -> AppResult<Option<CajaSesion>> {
    caja_repo::obtener_abierta(&state.pool)
}

#[tauri::command]
pub fn registrar_movimiento_caja(
    state: State<'_, AppState>,
    input: MovimientoCajaInput,
) -> AppResult<CajaSesionDetalle> {
    commands::requerir_sesion(&state)?;
    caja_repo::registrar_movimiento(&state.pool, &input)
}

#[tauri::command]
pub fn cerrar_caja(
    state: State<'_, AppState>,
    id: i64,
    monto_real: f64,
) -> AppResult<CajaSesionDetalle> {
    commands::requerir_sesion(&state)?;
    caja_repo::cerrar(&state.pool, id, monto_real)
}

#[tauri::command]
pub fn listar_cajas(
    state: State<'_, AppState>,
    desde: String,
    hasta: String,
) -> AppResult<Vec<CajaSesion>> {
    caja_repo::listar_sesiones(&state.pool, &desde, &hasta)
}

#[tauri::command]
pub fn obtener_caja(state: State<'_, AppState>, id: i64) -> AppResult<CajaSesionDetalle> {
    caja_repo::detalle(&state.pool, id)
}
