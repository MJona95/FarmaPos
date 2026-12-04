mod commands;
mod db;
mod domain;
mod error;
mod models;
mod pdf;

use std::sync::Mutex;

use tauri::Manager;

/// Estado compartido por todos los comandos. Contiene el pool de SQLite y la
/// sesión del usuario autenticado.
pub struct AppState {
    pub pool: db::DbPool,
    pub current_user: Mutex<Option<models::UsuarioPublico>>,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            let db_path = data_dir.join("farmacia.db");
            let pool = db::init(&db_path)?;
            db::usuarios_repo::seed_admin(&pool)?;
            app.manage(AppState {
                pool,
                current_user: Mutex::new(None),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::inventario::listar_medicamentos,
            commands::inventario::obtener_medicamento,
            commands::inventario::buscar_por_codigo,
            commands::inventario::crear_medicamento,
            commands::inventario::actualizar_medicamento,
            commands::inventario::listar_lotes,
            commands::inventario::lotes_por_vencer,
            commands::inventario::stock_bajo,
            commands::farmacos::listar_farmacos,
            commands::farmacos::crear_farmaco,
            commands::farmacos::actualizar_farmaco,
            commands::ventas::registrar_venta,
            commands::ventas::listar_ventas,
            commands::ventas::obtener_venta,
            commands::ventas::anular_venta,
            commands::compras::registrar_compra,
            commands::compras::listar_compras,
            commands::compras::obtener_compra,
            commands::caja::abrir_caja,
            commands::caja::obtener_caja_abierta,
            commands::caja::registrar_movimiento_caja,
            commands::caja::cerrar_caja,
            commands::caja::listar_cajas,
            commands::caja::obtener_caja,
            commands::config::get_config,
            commands::config::set_config,
            commands::impresion::generar_ticket_pdf,
            commands::impresion::generar_reporte_ventas_pdf,
            commands::impresion::generar_reporte_inventario_pdf,
            commands::impresion::generar_reporte_vencimientos_pdf,
            commands::impresion::generar_reporte_caja_pdf,
            commands::sync::get_sync_status,
            commands::sync::listar_cola,
            commands::sync::retry_failed,
            commands::sync::sync_now,
            commands::usuarios::login,
            commands::usuarios::logout,
            commands::usuarios::get_current_user,
            commands::usuarios::listar_usuarios,
            commands::usuarios::crear_usuario,
            commands::usuarios::cambiar_password,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
