//! Repositorio de ventas. Registra la venta, descuenta lotes con FEFO y deja
//! rastro en el kardex de movimientos.

use chrono::Local;
use rusqlite::{Connection, OptionalExtension, Row, params};
use uuid::Uuid;

use crate::db::{DbPool, sync_repo};
use crate::domain::fefo;
use crate::error::{AppError, AppResult};
use crate::models::{Venta, VentaDetalle, VentaInput, VentaItem};

const VENTA_COLUMNS: &str = "
    id, numero_ticket, fecha, subtotal, impuesto, descuento, total,
    metodo_pago, monto_recibido, cambio, estado, created_at
";

pub fn registrar_venta(
    pool: &DbPool,
    input: &VentaInput,
    usuario_id: Option<i64>,
) -> AppResult<VentaDetalle> {
    if input.items.is_empty() {
        return Err(AppError::Validation(
            "la venta no tiene ítems para cobrar".into(),
        ));
    }

    let mut conn = pool.get()?;
    let tx = conn.transaction()?;

    let ticket = generar_ticket();

    // (medicamento_id, primer_lote_id, nombre, cantidad, precio, descuento, subtotal)
    let mut lineas: Vec<(i64, Option<i64>, String, i64, f64, f64, f64)> = Vec::new();
    // (medicamento_id, lote_id, cantidad)
    let mut consumos: Vec<(i64, i64, i64)> = Vec::new();
    let mut subtotal_venta = 0.0;

    for item in &input.items {
        if item.cantidad <= 0 {
            return Err(AppError::Validation(
                "la cantidad debe ser mayor que cero".into(),
            ));
        }

        let (nombre, precio_catalogo): (String, f64) = tx
            .query_row(
                "SELECT nombre, precio_venta FROM medicamentos
                 WHERE id = ?1 AND activo = 1",
                [item.medicamento_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?
            .ok_or_else(|| {
                AppError::NotFound(format!("medicamento activo {}", item.medicamento_id))
            })?;

        let precio = item.precio_unitario.unwrap_or(precio_catalogo);
        let descuento = item.descuento.max(0.0);
        let subtotal = (precio * item.cantidad as f64 - descuento).max(0.0);

        let lotes: Vec<fefo::LoteDisponible> = {
            let mut stmt = tx.prepare(
                "SELECT id, cantidad_actual, fecha_vencimiento FROM lotes
                 WHERE medicamento_id = ?1 AND cantidad_actual > 0
                 ORDER BY fecha_vencimiento ASC",
            )?;
            let mapped = stmt.query_map([item.medicamento_id], |row| {
                Ok(fefo::LoteDisponible {
                    lote_id: row.get(0)?,
                    cantidad_actual: row.get(1)?,
                    fecha_vencimiento: row.get(2)?,
                })
            })?;
            mapped.collect::<rusqlite::Result<Vec<_>>>()?
        };

        let asignaciones = fefo::asignar_fefo(&lotes, item.cantidad).map_err(|err| match err {
            fefo::FefoError::StockInsuficiente {
                solicitado,
                disponible,
            } => AppError::StockInsuficiente {
                medicamento: nombre.clone(),
                solicitado,
                disponible,
            },
            otro => AppError::Validation(otro.to_string()),
        })?;

        let primer_lote = asignaciones.first().map(|a| a.lote_id);

        for asignacion in &asignaciones {
            tx.execute(
                "UPDATE lotes
                 SET cantidad_actual = cantidad_actual - ?2,
                     updated_at = datetime('now')
                 WHERE id = ?1",
                params![asignacion.lote_id, asignacion.cantidad],
            )?;
            consumos.push((item.medicamento_id, asignacion.lote_id, asignacion.cantidad));
        }

        subtotal_venta += subtotal;
        lineas.push((
            item.medicamento_id,
            primer_lote,
            nombre,
            item.cantidad,
            precio,
            descuento,
            subtotal,
        ));
    }

    let descuento_venta = input.descuento.max(0.0);
    let total = (subtotal_venta + input.impuesto - descuento_venta).max(0.0);
    let cambio = (input.monto_recibido - total).max(0.0);

    tx.execute(
        "INSERT INTO ventas (
            numero_ticket, subtotal, impuesto, descuento, total, metodo_pago,
            monto_recibido, cambio, caja_sesion_id, usuario_id
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            ticket,
            subtotal_venta,
            input.impuesto,
            descuento_venta,
            total,
            input.metodo_pago,
            input.monto_recibido,
            cambio,
            input.caja_sesion_id,
            usuario_id,
        ],
    )?;
    let venta_id = tx.last_insert_rowid();

    for (med_id, lote_id, nombre, cantidad, precio, descuento, subtotal) in &lineas {
        tx.execute(
            "INSERT INTO venta_items (
                venta_id, medicamento_id, lote_id, nombre_medicamento,
                cantidad, precio_unitario, descuento, subtotal
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                venta_id, med_id, lote_id, nombre, cantidad, precio, descuento, subtotal
            ],
        )?;
    }

    for (med_id, lote_id, cantidad) in &consumos {
        tx.execute(
            "INSERT INTO movimientos (tipo, medicamento_id, lote_id, cantidad, motivo, referencia, usuario_id)
             VALUES ('venta', ?1, ?2, ?3, 'venta en mostrador', ?4, ?5)",
            params![med_id, lote_id, cantidad, ticket, usuario_id],
        )?;
    }

    if let Some(caja_id) = input.caja_sesion_id {
        tx.execute(
            "INSERT INTO caja_movimientos (caja_sesion_id, tipo, monto, descripcion, referencia)
             VALUES (?1, 'venta', ?2, 'venta', ?3)",
            params![caja_id, total, ticket],
        )?;
    }

    let venta = get_venta_conn(&tx, venta_id)?
        .ok_or_else(|| AppError::Internal("no se pudo leer la venta recién creada".into()))?;
    let items = get_items_conn(&tx, venta_id)?;
    let detalle = VentaDetalle { venta, items };

    let payload = serde_json::to_string(&detalle)?;
    sync_repo::enqueue(&tx, "venta", venta_id, "create", Some(&payload))?;

    tx.commit()?;
    Ok(detalle)
}

pub fn listar_ventas(pool: &DbPool, limite: i64) -> AppResult<Vec<Venta>> {
    let conn = pool.get()?;
    let sql = format!("SELECT {VENTA_COLUMNS} FROM ventas ORDER BY fecha DESC, id DESC LIMIT ?1");
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map([limite], map_venta)?;

    let mut items = Vec::new();
    for row in rows {
        items.push(row?);
    }
    Ok(items)
}

pub fn obtener_venta(pool: &DbPool, id: i64) -> AppResult<VentaDetalle> {
    let conn = pool.get()?;
    let venta =
        get_venta_conn(&conn, id)?.ok_or_else(|| AppError::NotFound(format!("venta {id}")))?;
    let items = get_items_conn(&conn, id)?;
    Ok(VentaDetalle { venta, items })
}

/// Anula una venta y devuelve al stock las unidades consumidas, dejando
/// movimientos de devolución en el kardex.
pub fn anular_venta(pool: &DbPool, id: i64, usuario_id: Option<i64>) -> AppResult<Venta> {
    let mut conn = pool.get()?;
    let tx = conn.transaction()?;

    let venta =
        get_venta_conn(&tx, id)?.ok_or_else(|| AppError::NotFound(format!("venta {id}")))?;

    if venta.estado == "anulada" {
        return Err(AppError::Validation("la venta ya está anulada".into()));
    }

    let movimientos: Vec<(i64, Option<i64>, i64)> = {
        let mut stmt = tx.prepare(
            "SELECT medicamento_id, lote_id, cantidad FROM movimientos
             WHERE tipo = 'venta' AND referencia = ?1",
        )?;
        let mapped = stmt.query_map([&venta.numero_ticket], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })?;
        mapped.collect::<rusqlite::Result<Vec<_>>>()?
    };

    for (med_id, lote_id, cantidad) in movimientos {
        if let Some(lote) = lote_id {
            tx.execute(
                "UPDATE lotes
                 SET cantidad_actual = cantidad_actual + ?2,
                     updated_at = datetime('now')
                 WHERE id = ?1",
                params![lote, cantidad],
            )?;
        }
        tx.execute(
            "INSERT INTO movimientos (tipo, medicamento_id, lote_id, cantidad, motivo, referencia, usuario_id)
             VALUES ('devolucion', ?1, ?2, ?3, 'anulación de venta', ?4, ?5)",
            params![med_id, lote_id, cantidad, venta.numero_ticket, usuario_id],
        )?;
    }

    tx.execute(
        "UPDATE ventas SET estado = 'anulada', updated_at = datetime('now') WHERE id = ?1",
        [id],
    )?;

    let actualizada =
        get_venta_conn(&tx, id)?.ok_or_else(|| AppError::NotFound(format!("venta {id}")))?;

    let payload = serde_json::to_string(&actualizada)?;
    sync_repo::enqueue(&tx, "venta", id, "update", Some(&payload))?;

    tx.commit()?;
    Ok(actualizada)
}

fn generar_ticket() -> String {
    let ahora = Local::now();
    let uuid = Uuid::new_v4().simple().to_string();
    format!("T{}-{}", ahora.format("%Y%m%d%H%M%S"), &uuid[..6])
}

fn get_venta_conn(conn: &Connection, id: i64) -> AppResult<Option<Venta>> {
    let sql = format!("SELECT {VENTA_COLUMNS} FROM ventas WHERE id = ?1");
    let venta = conn.query_row(&sql, [id], map_venta).optional()?;
    Ok(venta)
}

fn get_items_conn(conn: &Connection, venta_id: i64) -> AppResult<Vec<VentaItem>> {
    let mut stmt = conn.prepare(
        "SELECT id, venta_id, medicamento_id, lote_id, nombre_medicamento,
                cantidad, precio_unitario, descuento, subtotal
         FROM venta_items
         WHERE venta_id = ?1
         ORDER BY id ASC",
    )?;

    let rows = stmt.query_map([venta_id], |row| {
        Ok(VentaItem {
            id: row.get(0)?,
            venta_id: row.get(1)?,
            medicamento_id: row.get(2)?,
            lote_id: row.get(3)?,
            nombre_medicamento: row.get(4)?,
            cantidad: row.get(5)?,
            precio_unitario: row.get(6)?,
            descuento: row.get(7)?,
            subtotal: row.get(8)?,
        })
    })?;

    let mut items = Vec::new();
    for row in rows {
        items.push(row?);
    }
    Ok(items)
}

fn map_venta(row: &Row<'_>) -> rusqlite::Result<Venta> {
    Ok(Venta {
        id: row.get(0)?,
        numero_ticket: row.get(1)?,
        fecha: row.get(2)?,
        subtotal: row.get(3)?,
        impuesto: row.get(4)?,
        descuento: row.get(5)?,
        total: row.get(6)?,
        metodo_pago: row.get(7)?,
        monto_recibido: row.get(8)?,
        cambio: row.get(9)?,
        estado: row.get(10)?,
        created_at: row.get(11)?,
    })
}
