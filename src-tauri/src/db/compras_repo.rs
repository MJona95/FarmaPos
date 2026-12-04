//! Repositorio de compras: recepción de facturas de proveedor, creación de lotes
//! y entrada al kardex.

use chrono::Local;
use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::db::{DbPool, sync_repo};
use crate::error::{AppError, AppResult};
use crate::models::{Compra, CompraDetalle, CompraInput, CompraItem};

const COMPRA_COLUMNS: &str = "
    id, proveedor_id, numero_factura, fecha, subtotal, impuesto, total,
    estado, notas, created_at
";

pub fn registrar_compra(
    pool: &DbPool,
    input: &CompraInput,
    usuario_id: Option<i64>,
) -> AppResult<CompraDetalle> {
    if input.items.is_empty() {
        return Err(AppError::Validation(
            "la compra no tiene ítems para recibir".into(),
        ));
    }

    let mut conn = pool.get()?;
    let tx = conn.transaction()?;

    let fecha = input
        .fecha
        .clone()
        .unwrap_or_else(|| Local::now().format("%Y-%m-%d").to_string());

    let subtotal: f64 = input
        .items
        .iter()
        .map(|item| item.costo_unitario * item.cantidad as f64)
        .sum();
    let impuesto = input.impuesto.max(0.0);
    let total = subtotal + impuesto;

    tx.execute(
        "INSERT INTO compras (
            proveedor_id, numero_factura, fecha, subtotal, impuesto, total,
            estado, notas, usuario_id
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'recibida', ?7, ?8)",
        params![
            input.proveedor_id,
            input.numero_factura.as_deref(),
            fecha,
            subtotal,
            impuesto,
            total,
            input.notas.as_deref(),
            usuario_id,
        ],
    )?;
    let compra_id = tx.last_insert_rowid();

    for item in &input.items {
        if item.cantidad <= 0 {
            return Err(AppError::Validation(
                "la cantidad recibida debe ser mayor que cero".into(),
            ));
        }
        if item.fecha_vencimiento.trim().is_empty() {
            return Err(AppError::Validation(
                "cada ítem requiere fecha de vencimiento".into(),
            ));
        }

        let subtotal_item = item.costo_unitario * item.cantidad as f64;

        tx.execute(
            "INSERT INTO compra_items (
                compra_id, medicamento_id, cantidad, costo_unitario,
                subtotal, lote_codigo, fecha_vencimiento
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                compra_id,
                item.medicamento_id,
                item.cantidad,
                item.costo_unitario,
                subtotal_item,
                item.lote_codigo.as_deref(),
                item.fecha_vencimiento,
            ],
        )?;

        tx.execute(
            "INSERT INTO lotes (
                medicamento_id, compra_id, codigo_lote, cantidad_inicial,
                cantidad_actual, costo_unitario, fecha_vencimiento
             ) VALUES (?1, ?2, ?3, ?4, ?4, ?5, ?6)",
            params![
                item.medicamento_id,
                compra_id,
                item.lote_codigo.as_deref(),
                item.cantidad,
                item.costo_unitario,
                item.fecha_vencimiento,
            ],
        )?;
        let lote_id = tx.last_insert_rowid();

        tx.execute(
            "INSERT INTO movimientos (tipo, medicamento_id, lote_id, cantidad, motivo, referencia, usuario_id)
             VALUES ('compra', ?1, ?2, ?3, 'recepción de compra', ?4, ?5)",
            params![
                item.medicamento_id,
                lote_id,
                item.cantidad,
                input.numero_factura.as_deref(),
                usuario_id,
            ],
        )?;

        tx.execute(
            "UPDATE medicamentos
             SET precio_compra = ?2, updated_at = datetime('now')
             WHERE id = ?1",
            params![item.medicamento_id, item.costo_unitario],
        )?;
    }

    let compra = get_compra_conn(&tx, compra_id)?
        .ok_or_else(|| AppError::Internal("no se pudo leer la compra recién creada".into()))?;
    let items = get_items_conn(&tx, compra_id)?;
    let detalle = CompraDetalle { compra, items };

    let payload = serde_json::to_string(&detalle)?;
    sync_repo::enqueue(&tx, "compra", compra_id, "create", Some(&payload))?;

    tx.commit()?;
    Ok(detalle)
}

pub fn listar_compras(pool: &DbPool, limite: i64) -> AppResult<Vec<Compra>> {
    let conn = pool.get()?;
    let sql = format!("SELECT {COMPRA_COLUMNS} FROM compras ORDER BY fecha DESC, id DESC LIMIT ?1");
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map([limite], map_compra)?;

    let mut items = Vec::new();
    for row in rows {
        items.push(row?);
    }
    Ok(items)
}

pub fn obtener_compra(pool: &DbPool, id: i64) -> AppResult<CompraDetalle> {
    let conn = pool.get()?;
    let compra =
        get_compra_conn(&conn, id)?.ok_or_else(|| AppError::NotFound(format!("compra {id}")))?;
    let items = get_items_conn(&conn, id)?;
    Ok(CompraDetalle { compra, items })
}

fn get_compra_conn(conn: &Connection, id: i64) -> AppResult<Option<Compra>> {
    let sql = format!("SELECT {COMPRA_COLUMNS} FROM compras WHERE id = ?1");
    let compra = conn.query_row(&sql, [id], map_compra).optional()?;
    Ok(compra)
}

fn get_items_conn(conn: &Connection, compra_id: i64) -> AppResult<Vec<CompraItem>> {
    let mut stmt = conn.prepare(
        "SELECT id, compra_id, medicamento_id, cantidad, costo_unitario,
                subtotal, lote_codigo, fecha_vencimiento
         FROM compra_items
         WHERE compra_id = ?1
         ORDER BY id ASC",
    )?;

    let rows = stmt.query_map([compra_id], |row| {
        Ok(CompraItem {
            id: row.get(0)?,
            compra_id: row.get(1)?,
            medicamento_id: row.get(2)?,
            cantidad: row.get(3)?,
            costo_unitario: row.get(4)?,
            subtotal: row.get(5)?,
            lote_codigo: row.get(6)?,
            fecha_vencimiento: row.get(7)?,
        })
    })?;

    let mut items = Vec::new();
    for row in rows {
        items.push(row?);
    }
    Ok(items)
}

fn map_compra(row: &Row<'_>) -> rusqlite::Result<Compra> {
    Ok(Compra {
        id: row.get(0)?,
        proveedor_id: row.get(1)?,
        numero_factura: row.get(2)?,
        fecha: row.get(3)?,
        subtotal: row.get(4)?,
        impuesto: row.get(5)?,
        total: row.get(6)?,
        estado: row.get(7)?,
        notas: row.get(8)?,
        created_at: row.get(9)?,
    })
}
