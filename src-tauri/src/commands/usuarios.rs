use tauri::State;

use crate::AppState;
use crate::commands;
use crate::db::usuarios_repo;
use crate::error::{AppError, AppResult};
use crate::models::{CambiarPasswordInput, CrearUsuarioInput, UsuarioPublico};

#[tauri::command]
pub fn login(
    state: State<'_, AppState>,
    usuario: String,
    password: String,
) -> AppResult<UsuarioPublico> {
    let user = usuarios_repo::verificar(&state.pool, &usuario, &password)?
        .ok_or_else(|| AppError::Validation("usuario o contraseña incorrectos".into()))?;

    *state.current_user.lock().unwrap() = Some(user.clone());
    Ok(user)
}

#[tauri::command]
pub fn logout(state: State<'_, AppState>) {
    *state.current_user.lock().unwrap() = None;
}

#[tauri::command]
pub fn get_current_user(state: State<'_, AppState>) -> Option<UsuarioPublico> {
    state.current_user.lock().unwrap().clone()
}

#[tauri::command]
pub fn listar_usuarios(state: State<'_, AppState>) -> AppResult<Vec<UsuarioPublico>> {
    commands::requerir_admin(&state)?;
    usuarios_repo::listar(&state.pool)
}

#[tauri::command]
pub fn crear_usuario(
    state: State<'_, AppState>,
    input: CrearUsuarioInput,
) -> AppResult<UsuarioPublico> {
    commands::requerir_admin(&state)?;
    usuarios_repo::crear(&state.pool, &input)
}

#[tauri::command]
pub fn cambiar_password(state: State<'_, AppState>, input: CambiarPasswordInput) -> AppResult<()> {
    let actor = commands::requerir_sesion(&state)?;

    if actor.rol != "admin" {
        if input.usuario_id != actor.id {
            return Err(AppError::Validation(
                "sin permisos sobre ese usuario".into(),
            ));
        }
        let actual = input
            .password_actual
            .as_deref()
            .ok_or_else(|| AppError::Validation("contraseña actual requerida".into()))?;
        usuarios_repo::verificar(&state.pool, &actor.usuario, actual)?
            .ok_or_else(|| AppError::Validation("contraseña actual incorrecta".into()))?;
    }

    usuarios_repo::cambiar_password(&state.pool, input.usuario_id, &input.password_nueva)
}
