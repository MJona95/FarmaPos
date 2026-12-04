use tauri::State;

use crate::AppState;
use crate::commands;
use crate::db::ventas_repo;
use crate::error::AppResult;
use crate::models::{Venta, VentaDetalle, VentaInput};

#[tauri::command]
pub fn registrar_venta(state: State<'_, AppState>, input: VentaInput) -> AppResult<VentaDetalle> {
    let usuario = commands::requerir_sesion(&state)?;
    ventas_repo::registrar_venta(&state.pool, &input, Some(usuario.id))
}

#[tauri::command]
pub fn listar_ventas(state: State<'_, AppState>, limite: Option<i64>) -> AppResult<Vec<Venta>> {
    ventas_repo::listar_ventas(&state.pool, limite.unwrap_or(50))
}

#[tauri::command]
pub fn obtener_venta(state: State<'_, AppState>, id: i64) -> AppResult<VentaDetalle> {
    ventas_repo::obtener_venta(&state.pool, id)
}

#[tauri::command]
pub fn anular_venta(state: State<'_, AppState>, id: i64) -> AppResult<Venta> {
    let admin = commands::requerir_admin(&state)?;
    ventas_repo::anular_venta(&state.pool, id, Some(admin.id))
}
