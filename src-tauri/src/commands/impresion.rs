//! Generación de PDFs (ticket y reportes) y apertura con el visor del sistema.

use std::path::PathBuf;

use chrono::Local;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_opener::OpenerExt;
use uuid::Uuid;

use crate::AppState;
use crate::commands;
use crate::db::{caja_repo, config_repo, reportes_repo, ventas_repo};
use crate::error::{AppError, AppResult};
use crate::models::ArchivoGenerado;
use crate::pdf;

#[tauri::command]
pub fn generar_ticket_pdf(
    app: AppHandle,
    state: State<'_, AppState>,
    venta_id: i64,
) -> AppResult<ArchivoGenerado> {
    commands::requerir_sesion(&state)?;
    let venta = ventas_repo::obtener_venta(&state.pool, venta_id)?;
    let config = config_repo::obtener(&state.pool)?;
    let bytes = pdf::render_ticket(&venta, &config);

    let dir = directorio(&app, "tickets")?;
    let nombre = nombre_archivo(&format!("ticket-{}", venta.venta.numero_ticket));
    guardar_y_abrir(&app, dir, nombre, bytes)
}

#[tauri::command]
pub fn generar_reporte_ventas_pdf(
    app: AppHandle,
    state: State<'_, AppState>,
    desde: String,
    hasta: String,
) -> AppResult<ArchivoGenerado> {
    commands::requerir_admin(&state)?;
    let reporte = reportes_repo::reporte_ventas(&state.pool, &desde, &hasta)?;
    let config = config_repo::obtener(&state.pool)?;
    let bytes = pdf::render_reporte_ventas(&reporte, &config);

    let dir = directorio(&app, "reportes")?;
    let nombre = nombre_archivo(&format!("reporte-ventas-{desde}_{hasta}"));
    guardar_y_abrir(&app, dir, nombre, bytes)
}

#[tauri::command]
pub fn generar_reporte_inventario_pdf(
    app: AppHandle,
    state: State<'_, AppState>,
) -> AppResult<ArchivoGenerado> {
    commands::requerir_admin(&state)?;
    let reporte = reportes_repo::reporte_inventario(&state.pool)?;
    let config = config_repo::obtener(&state.pool)?;
    let bytes = pdf::render_reporte_inventario(&reporte, &config);

    let dir = directorio(&app, "reportes")?;
    let nombre = nombre_archivo("reporte-inventario");
    guardar_y_abrir(&app, dir, nombre, bytes)
}

#[tauri::command]
pub fn generar_reporte_vencimientos_pdf(
    app: AppHandle,
    state: State<'_, AppState>,
    dias: Option<i64>,
) -> AppResult<ArchivoGenerado> {
    commands::requerir_admin(&state)?;
    let dias = dias.unwrap_or(90);
    let reporte = reportes_repo::reporte_vencimientos(&state.pool, dias)?;
    let config = config_repo::obtener(&state.pool)?;
    let bytes = pdf::render_reporte_vencimientos(&reporte, &config);

    let dir = directorio(&app, "reportes")?;
    let nombre = nombre_archivo(&format!("reporte-vencimientos-{dias}d"));
    guardar_y_abrir(&app, dir, nombre, bytes)
}

#[tauri::command]
pub fn generar_reporte_caja_pdf(
    app: AppHandle,
    state: State<'_, AppState>,
    desde: String,
    hasta: String,
) -> AppResult<ArchivoGenerado> {
    commands::requerir_admin(&state)?;
    let reporte = caja_repo::reporte(&state.pool, &desde, &hasta)?;
    let config = config_repo::obtener(&state.pool)?;
    let bytes = pdf::render_reporte_caja(&reporte, &config);

    let dir = directorio(&app, "reportes")?;
    let nombre = nombre_archivo(&format!("reporte-caja-{desde}_{hasta}"));
    guardar_y_abrir(&app, dir, nombre, bytes)
}

fn directorio(app: &AppHandle, sub: &str) -> AppResult<PathBuf> {
    let base = app
        .path()
        .app_data_dir()
        .map_err(|err| AppError::Internal(err.to_string()))?
        .join("pdf")
        .join(sub);
    std::fs::create_dir_all(&base)?;
    Ok(base)
}

fn nombre_archivo(prefijo: &str) -> String {
    let ts = Local::now().format("%Y%m%d_%H%M%S");
    let sufijo = Uuid::new_v4().simple().to_string();
    format!("{prefijo}_{ts}_{}.pdf", &sufijo[..6])
}

fn guardar_y_abrir(
    app: &AppHandle,
    dir: PathBuf,
    nombre: String,
    bytes: Vec<u8>,
) -> AppResult<ArchivoGenerado> {
    let ruta = dir.join(&nombre);
    std::fs::write(&ruta, bytes)?;

    let path = ruta.to_string_lossy().to_string();
    // Si no hay visor de PDF, igualmente devolvemos la ruta generada.
    let _ = app.opener().open_path(path.clone(), None::<&str>);

    Ok(ArchivoGenerado { path, nombre })
}
