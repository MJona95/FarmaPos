use tauri::State;

use crate::AppState;
use crate::db::inventario_repo;
use crate::error::AppResult;
use crate::models::{Lote, LoteDetalle, Medicamento, MedicamentoInput};

#[tauri::command]
pub fn listar_medicamentos(
    state: State<'_, AppState>,
    busqueda: Option<String>,
    solo_activos: Option<bool>,
) -> AppResult<Vec<Medicamento>> {
    inventario_repo::listar_medicamentos(
        &state.pool,
        busqueda.as_deref(),
        solo_activos.unwrap_or(true),
    )
}

#[tauri::command]
pub fn obtener_medicamento(state: State<'_, AppState>, id: i64) -> AppResult<Medicamento> {
    inventario_repo::obtener_medicamento(&state.pool, id)
}

#[tauri::command]
pub fn buscar_por_codigo(
    state: State<'_, AppState>,
    codigo: String,
) -> AppResult<Option<Medicamento>> {
    inventario_repo::buscar_por_codigo(&state.pool, &codigo)
}

#[tauri::command]
pub fn crear_medicamento(
    state: State<'_, AppState>,
    input: MedicamentoInput,
) -> AppResult<Medicamento> {
    inventario_repo::crear_medicamento(&state.pool, &input)
}

#[tauri::command]
pub fn actualizar_medicamento(
    state: State<'_, AppState>,
    id: i64,
    input: MedicamentoInput,
) -> AppResult<Medicamento> {
    inventario_repo::actualizar_medicamento(&state.pool, id, &input)
}

#[tauri::command]
pub fn listar_lotes(state: State<'_, AppState>, medicamento_id: i64) -> AppResult<Vec<Lote>> {
    inventario_repo::listar_lotes(&state.pool, medicamento_id)
}

#[tauri::command]
pub fn lotes_por_vencer(
    state: State<'_, AppState>,
    dias: Option<i64>,
) -> AppResult<Vec<LoteDetalle>> {
    inventario_repo::lotes_por_vencer(&state.pool, dias.unwrap_or(30))
}

#[tauri::command]
pub fn stock_bajo(state: State<'_, AppState>) -> AppResult<Vec<Medicamento>> {
    inventario_repo::stock_bajo(&state.pool)
}
