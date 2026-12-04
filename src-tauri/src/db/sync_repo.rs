//! Cola de sincronización offline-first. Toda mutación local relevante se
//! registra aquí para enviarse al servidor cuando exista conectividad.

use rusqlite::{Connection, Row, params};

use crate::db::DbPool;
use crate::error::AppResult;
use crate::models::{SyncQueueItem, SyncStatus};

/// Encola una operación. Pensado para llamarse dentro de la misma transacción
/// que la mutación original, garantizando atomicidad.
pub fn enqueue(
    conn: &Connection,
    entity_type: &str,
    entity_id: i64,
    operation: &str,
    payload: Option<&str>,
) -> AppResult<i64> {
    conn.execute(
        "INSERT INTO sync_queue (entity_type, entity_id, operation, payload)
         VALUES (?1, ?2, ?3, ?4)",
        params![entity_type, entity_id, operation, payload],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn status(pool: &DbPool) -> AppResult<SyncStatus> {
    let conn = pool.get()?;

    let pending = count_by_status(&conn, "pendiente")?;
    let sent = count_by_status(&conn, "enviado")?;
    let error = count_by_status(&conn, "error")?;

    let last_sync: Option<String> = conn.query_row(
        "SELECT MAX(synced_at) FROM sync_queue WHERE status = 'enviado'",
        [],
        |row| row.get(0),
    )?;

    Ok(SyncStatus {
        pending,
        sent,
        error,
        last_sync,
    })
}

fn count_by_status(conn: &Connection, status: &str) -> AppResult<i64> {
    let total = conn.query_row(
        "SELECT COUNT(*) FROM sync_queue WHERE status = ?1",
        [status],
        |row| row.get(0),
    )?;
    Ok(total)
}

pub fn listar_cola(pool: &DbPool, status_filter: Option<&str>) -> AppResult<Vec<SyncQueueItem>> {
    let conn = pool.get()?;

    let mut stmt = match status_filter {
        Some(_) => conn.prepare(
            "SELECT id, entity_type, entity_id, operation, payload, status, attempts,
                    last_error, created_at, updated_at, synced_at
             FROM sync_queue
             WHERE status = ?1
             ORDER BY created_at ASC",
        )?,
        None => conn.prepare(
            "SELECT id, entity_type, entity_id, operation, payload, status, attempts,
                    last_error, created_at, updated_at, synced_at
             FROM sync_queue
             ORDER BY created_at ASC",
        )?,
    };

    let rows = match status_filter {
        Some(status) => stmt.query_map([status], map_sync)?,
        None => stmt.query_map([], map_sync)?,
    };

    let mut items = Vec::new();
    for row in rows {
        items.push(row?);
    }
    Ok(items)
}

pub fn marcar_enviado(pool: &DbPool, id: i64) -> AppResult<()> {
    let conn = pool.get()?;
    conn.execute(
        "UPDATE sync_queue
         SET status = 'enviado',
             attempts = attempts + 1,
             last_error = NULL,
             synced_at = datetime('now'),
             updated_at = datetime('now')
         WHERE id = ?1",
        [id],
    )?;
    Ok(())
}

pub fn marcar_error(pool: &DbPool, id: i64, mensaje: &str) -> AppResult<()> {
    let mut conn = pool.get()?;
    let tx = conn.transaction()?;

    tx.execute(
        "UPDATE sync_queue
         SET status = 'error',
             attempts = attempts + 1,
             last_error = ?2,
             updated_at = datetime('now')
         WHERE id = ?1",
        params![id, mensaje],
    )?;

    tx.execute(
        "INSERT INTO sync_log (queue_id, level, message) VALUES (?1, 'error', ?2)",
        params![id, mensaje],
    )?;

    tx.commit()?;
    Ok(())
}

/// Devuelve a 'pendiente' todos los registros en 'error'. Retorna cuántos se
/// reencolaron.
pub fn reintentar_fallidos(pool: &DbPool) -> AppResult<usize> {
    let conn = pool.get()?;
    let affected = conn.execute(
        "UPDATE sync_queue
         SET status = 'pendiente',
             last_error = NULL,
             updated_at = datetime('now')
         WHERE status = 'error'",
        [],
    )?;
    Ok(affected)
}

fn map_sync(row: &Row<'_>) -> rusqlite::Result<SyncQueueItem> {
    Ok(SyncQueueItem {
        id: row.get(0)?,
        entity_type: row.get(1)?,
        entity_id: row.get(2)?,
        operation: row.get(3)?,
        payload: row.get(4)?,
        status: row.get(5)?,
        attempts: row.get(6)?,
        last_error: row.get(7)?,
        created_at: row.get(8)?,
        updated_at: row.get(9)?,
        synced_at: row.get(10)?,
    })
}
