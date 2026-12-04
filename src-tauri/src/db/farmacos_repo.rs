//! Catálogo de fármacos (principios activos) y composición de medicamentos.

use std::collections::HashSet;

use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::db::{DbPool, sync_repo};
use crate::error::{AppError, AppResult};
use crate::models::{ComponenteInput, Farmaco, FarmacoInput, MedicamentoFarmaco};

const FARMACO_COLUMNS: &str =
    "id, nombre, concentracion_referencia, descripcion, activo, created_at, updated_at";

pub fn listar(
    pool: &DbPool,
    busqueda: Option<&str>,
    solo_activos: bool,
) -> AppResult<Vec<Farmaco>> {
    let conn = pool.get()?;
    let sql = format!(
        "SELECT {FARMACO_COLUMNS}
         FROM farmacos
         WHERE (?1 = 0 OR activo = 1)
           AND (?2 IS NULL OR nombre LIKE '%' || ?2 || '%')
         ORDER BY nombre COLLATE NOCASE"
    );

    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(params![solo_activos as i64, busqueda], map_farmaco)?;

    let mut items = Vec::new();
    for row in rows {
        items.push(row?);
    }
    Ok(items)
}

pub fn crear(pool: &DbPool, input: &FarmacoInput) -> AppResult<Farmaco> {
    let nombre = input.nombre.trim();
    if nombre.is_empty() {
        return Err(AppError::Validation(
            "el nombre del fármaco no puede estar vacío".into(),
        ));
    }

    let mut conn = pool.get()?;
    let tx = conn.transaction()?;

    tx.execute(
        "INSERT INTO farmacos (nombre, concentracion_referencia, descripcion, activo)
         VALUES (?1, ?2, ?3, ?4)",
        params![
            nombre,
            input.concentracion_referencia.as_deref(),
            input.descripcion.as_deref(),
            input.activo.unwrap_or(true) as i64,
        ],
    )?;

    let id = tx.last_insert_rowid();
    let farmaco = get_conn(&tx, id)?
        .ok_or_else(|| AppError::Internal("no se pudo leer el fármaco creado".into()))?;

    let payload = serde_json::to_string(&farmaco)?;
    sync_repo::enqueue(&tx, "farmaco", id, "create", Some(&payload))?;

    tx.commit()?;
    Ok(farmaco)
}

pub fn actualizar(pool: &DbPool, id: i64, input: &FarmacoInput) -> AppResult<Farmaco> {
    let nombre = input.nombre.trim();
    if nombre.is_empty() {
        return Err(AppError::Validation(
            "el nombre del fármaco no puede estar vacío".into(),
        ));
    }

    let mut conn = pool.get()?;
    let tx = conn.transaction()?;

    if get_conn(&tx, id)?.is_none() {
        return Err(AppError::NotFound(format!("fármaco {id}")));
    }

    tx.execute(
        "UPDATE farmacos SET
            nombre                   = ?2,
            concentracion_referencia = ?3,
            descripcion              = ?4,
            activo                   = COALESCE(?5, activo),
            updated_at               = datetime('now')
         WHERE id = ?1",
        params![
            id,
            nombre,
            input.concentracion_referencia.as_deref(),
            input.descripcion.as_deref(),
            input.activo.map(|b| b as i64),
        ],
    )?;

    let farmaco = get_conn(&tx, id)?.ok_or_else(|| AppError::NotFound(format!("fármaco {id}")))?;

    let payload = serde_json::to_string(&farmaco)?;
    sync_repo::enqueue(&tx, "farmaco", id, "update", Some(&payload))?;

    tx.commit()?;
    Ok(farmaco)
}

pub fn listar_por_medicamento_conn(
    conn: &Connection,
    medicamento_id: i64,
) -> AppResult<Vec<MedicamentoFarmaco>> {
    let mut stmt = conn.prepare(
        "SELECT mf.id, mf.medicamento_id, mf.farmaco_id, f.nombre,
                mf.concentracion, mf.orden
         FROM medicamento_farmaco mf
         JOIN farmacos f ON f.id = mf.farmaco_id
         WHERE mf.medicamento_id = ?1
         ORDER BY mf.orden ASC, mf.id ASC",
    )?;

    let rows = stmt.query_map([medicamento_id], map_componente)?;
    let mut items = Vec::new();
    for row in rows {
        items.push(row?);
    }
    Ok(items)
}

/// Reemplaza la composición de un medicamento. Debe ejecutarse dentro de la
/// misma transacción que crea/actualiza el medicamento.
pub fn sincronizar_componentes(
    conn: &Connection,
    medicamento_id: i64,
    componentes: &[ComponenteInput],
) -> AppResult<()> {
    let existentes: HashSet<i64> = {
        let mut stmt =
            conn.prepare("SELECT farmaco_id FROM medicamento_farmaco WHERE medicamento_id = ?1")?;
        let rows = stmt.query_map([medicamento_id], |row| row.get(0))?;
        let mut set = HashSet::new();
        for row in rows {
            set.insert(row?);
        }
        set
    };

    conn.execute(
        "DELETE FROM medicamento_farmaco WHERE medicamento_id = ?1",
        [medicamento_id],
    )?;

    let mut vistos = HashSet::new();

    for (orden, componente) in componentes.iter().enumerate() {
        if componente.farmaco_id <= 0 {
            return Err(AppError::Validation("fármaco inválido".into()));
        }
        if !vistos.insert(componente.farmaco_id) {
            return Err(AppError::Validation(
                "un fármaco no puede repetirse en la composición".into(),
            ));
        }

        let activo: Option<bool> = conn
            .query_row(
                "SELECT activo FROM farmacos WHERE id = ?1",
                [componente.farmaco_id],
                |row| row.get(0),
            )
            .optional()?;

        match activo {
            Some(true) => {}
            Some(false) if existentes.contains(&componente.farmaco_id) => {}
            Some(false) => {
                return Err(AppError::Validation(
                    "el fármaco seleccionado está inactivo".into(),
                ));
            }
            None => {
                return Err(AppError::NotFound(format!(
                    "fármaco {}",
                    componente.farmaco_id
                )));
            }
        }

        conn.execute(
            "INSERT INTO medicamento_farmaco
                (medicamento_id, farmaco_id, concentracion, orden)
             VALUES (?1, ?2, ?3, ?4)",
            params![
                medicamento_id,
                componente.farmaco_id,
                componente.concentracion.trim(),
                orden as i64,
            ],
        )?;
    }

    Ok(())
}

/// Resumen textual de la composición, usado para conservar los campos
/// heredados `principio_activo` y `concentracion`.
pub fn resumen_componentes(
    conn: &Connection,
    medicamento_id: i64,
) -> AppResult<(Option<String>, Option<String>)> {
    let componentes = listar_por_medicamento_conn(conn, medicamento_id)?;
    if componentes.is_empty() {
        return Ok((None, None));
    }

    let principio = componentes
        .iter()
        .map(|c| c.nombre_farmaco.as_str())
        .collect::<Vec<_>>()
        .join(" + ");

    let concentracion = componentes
        .iter()
        .map(|c| c.concentracion.trim())
        .filter(|c| !c.is_empty())
        .collect::<Vec<_>>()
        .join(" + ");

    Ok((
        Some(principio),
        if concentracion.is_empty() {
            None
        } else {
            Some(concentracion)
        },
    ))
}

fn get_conn(conn: &Connection, id: i64) -> AppResult<Option<Farmaco>> {
    let sql = format!("SELECT {FARMACO_COLUMNS} FROM farmacos WHERE id = ?1");
    Ok(conn.query_row(&sql, [id], map_farmaco).optional()?)
}

fn map_farmaco(row: &Row<'_>) -> rusqlite::Result<Farmaco> {
    Ok(Farmaco {
        id: row.get(0)?,
        nombre: row.get(1)?,
        concentracion_referencia: row.get(2)?,
        descripcion: row.get(3)?,
        activo: row.get(4)?,
        created_at: row.get(5)?,
        updated_at: row.get(6)?,
    })
}

fn map_componente(row: &Row<'_>) -> rusqlite::Result<MedicamentoFarmaco> {
    Ok(MedicamentoFarmaco {
        id: row.get(0)?,
        medicamento_id: row.get(1)?,
        farmaco_id: row.get(2)?,
        nombre_farmaco: row.get(3)?,
        concentracion: row.get(4)?,
        orden: row.get(5)?,
    })
}
