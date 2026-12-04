//! Comandos `#[tauri::command]` expuestos al frontend.

use tauri::State;

use crate::AppState;
use crate::error::{AppError, AppResult};
use crate::models::UsuarioPublico;

pub mod caja;
pub mod compras;
pub mod config;
pub mod farmacos;
pub mod impresion;
pub mod inventario;
pub mod sync;
pub mod usuarios;
pub mod ventas;

/// Devuelve el usuario autenticado o un error si no hay sesión activa.
pub fn requerir_sesion(state: &State<'_, AppState>) -> AppResult<UsuarioPublico> {
    state
        .current_user
        .lock()
        .unwrap()
        .clone()
        .ok_or_else(|| AppError::Validation("sesión no iniciada".into()))
}

/// Devuelve el usuario autenticado exigiendo rol `admin`.
pub fn requerir_admin(state: &State<'_, AppState>) -> AppResult<UsuarioPublico> {
    let usuario = requerir_sesion(state)?;
    if usuario.rol != "admin" {
        return Err(AppError::Validation(
            "se requiere rol administrador para esta acción".into(),
        ));
    }
    Ok(usuario)
}
