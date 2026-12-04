//! Configuración editable de la empresa (encabezados de ticket y reportes).

use rusqlite::{Connection, OptionalExtension, params};

use crate::db::DbPool;
use crate::error::AppResult;
use crate::models::ConfigEmpresa;

pub fn obtener(pool: &DbPool) -> AppResult<ConfigEmpresa> {
    let conn = pool.get()?;
    let defaults = ConfigEmpresa::default();

    Ok(ConfigEmpresa {
        nombre: leer(&conn, "empresa_nombre").unwrap_or(defaults.nombre),
        direccion: leer(&conn, "empresa_direccion").unwrap_or(defaults.direccion),
        telefono: leer(&conn, "empresa_telefono").unwrap_or(defaults.telefono),
        identificacion: leer(&conn, "empresa_identificacion").unwrap_or(defaults.identificacion),
        moneda: leer(&conn, "moneda").unwrap_or(defaults.moneda),
        pie_ticket: leer(&conn, "ticket_pie").unwrap_or(defaults.pie_ticket),
    })
}

pub fn guardar(pool: &DbPool, config: &ConfigEmpresa) -> AppResult<ConfigEmpresa> {
    let mut conn = pool.get()?;
    let tx = conn.transaction()?;

    let pares: [(&str, &str); 6] = [
        ("empresa_nombre", &config.nombre),
        ("empresa_direccion", &config.direccion),
        ("empresa_telefono", &config.telefono),
        ("empresa_identificacion", &config.identificacion),
        ("moneda", &config.moneda),
        ("ticket_pie", &config.pie_ticket),
    ];

    for (clave, valor) in pares {
        tx.execute(
            "INSERT INTO app_config (clave, valor) VALUES (?1, ?2)
             ON CONFLICT (clave) DO UPDATE SET
                valor = excluded.valor,
                updated_at = datetime('now')",
            params![clave, valor],
        )?;
    }

    tx.commit()?;
    obtener(pool)
}

fn leer(conn: &Connection, clave: &str) -> Option<String> {
    conn.query_row(
        "SELECT valor FROM app_config WHERE clave = ?1",
        [clave],
        |row| row.get(0),
    )
    .optional()
    .ok()
    .flatten()
}
