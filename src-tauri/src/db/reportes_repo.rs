//! Consultas de agregación para los reportes PDF.

use rusqlite::{Connection, params};

use crate::db::DbPool;
use crate::error::AppResult;
use crate::models::{
    ItemInventario, LoteVencimiento, ProductoVendido, ReporteInventario, ReporteVencimientos,
    ReporteVentas, ResumenInventario, ResumenMetodoPago, ResumenVencimientos,
};

pub fn reporte_ventas(pool: &DbPool, desde: &str, hasta: &str) -> AppResult<ReporteVentas> {
    let conn = pool.get()?;

    let (total_ventas, subtotal, impuesto, descuento, cantidad_tickets): (f64, f64, f64, f64, i64) =
        conn.query_row(
            "SELECT COALESCE(SUM(total), 0), COALESCE(SUM(subtotal), 0),
                    COALESCE(SUM(impuesto), 0), COALESCE(SUM(descuento), 0), COUNT(*)
             FROM ventas
             WHERE date(fecha) BETWEEN ?1 AND ?2 AND estado != 'anulada'",
            params![desde, hasta],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                ))
            },
        )?;

    let (cantidad_anuladas, total_anuladas): (i64, f64) = conn.query_row(
        "SELECT COUNT(*), COALESCE(SUM(total), 0)
         FROM ventas
         WHERE date(fecha) BETWEEN ?1 AND ?2 AND estado = 'anulada'",
        params![desde, hasta],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;

    let ticket_promedio = if cantidad_tickets > 0 {
        total_ventas / cantidad_tickets as f64
    } else {
        0.0
    };

    let por_metodo_pago = listar_por_metodo(&conn, desde, hasta)?;
    let top_productos = listar_top_productos(&conn, desde, hasta)?;

    Ok(ReporteVentas {
        desde: desde.to_string(),
        hasta: hasta.to_string(),
        total_ventas,
        subtotal,
        impuesto,
        descuento,
        cantidad_tickets,
        ticket_promedio,
        cantidad_anuladas,
        total_anuladas,
        por_metodo_pago,
        top_productos,
    })
}

fn listar_por_metodo(
    conn: &Connection,
    desde: &str,
    hasta: &str,
) -> AppResult<Vec<ResumenMetodoPago>> {
    let mut stmt = conn.prepare(
        "SELECT metodo_pago, COUNT(*), COALESCE(SUM(total), 0)
         FROM ventas
         WHERE date(fecha) BETWEEN ?1 AND ?2 AND estado != 'anulada'
         GROUP BY metodo_pago
         ORDER BY 3 DESC",
    )?;

    let rows = stmt.query_map(params![desde, hasta], |row| {
        Ok(ResumenMetodoPago {
            metodo_pago: row.get(0)?,
            cantidad: row.get(1)?,
            total: row.get(2)?,
        })
    })?;

    let mut items = Vec::new();
    for row in rows {
        items.push(row?);
    }
    Ok(items)
}

fn listar_top_productos(
    conn: &Connection,
    desde: &str,
    hasta: &str,
) -> AppResult<Vec<ProductoVendido>> {
    let mut stmt = conn.prepare(
        "SELECT vi.medicamento_id, vi.nombre_medicamento,
                SUM(vi.cantidad), COALESCE(SUM(vi.subtotal), 0)
         FROM venta_items vi
         JOIN ventas v ON v.id = vi.venta_id
         WHERE date(v.fecha) BETWEEN ?1 AND ?2 AND v.estado != 'anulada'
         GROUP BY vi.medicamento_id, vi.nombre_medicamento
         ORDER BY 4 DESC
         LIMIT 15",
    )?;

    let rows = stmt.query_map(params![desde, hasta], |row| {
        Ok(ProductoVendido {
            medicamento_id: row.get(0)?,
            nombre: row.get(1)?,
            cantidad: row.get(2)?,
            total: row.get(3)?,
        })
    })?;

    let mut items = Vec::new();
    for row in rows {
        items.push(row?);
    }
    Ok(items)
}

pub fn reporte_inventario(pool: &DbPool) -> AppResult<ReporteInventario> {
    let conn = pool.get()?;
    let mut stmt = conn.prepare(
        "SELECT m.id, m.nombre, m.codigo_barras,
                COALESCE((SELECT SUM(l.cantidad_actual) FROM lotes l
                          WHERE l.medicamento_id = m.id AND l.cantidad_actual > 0), 0) AS stock,
                m.stock_minimo, m.precio_compra, m.precio_venta
         FROM medicamentos m
         WHERE m.activo = 1
         ORDER BY m.nombre COLLATE NOCASE",
    )?;

    let rows = stmt.query_map([], |row| {
        let stock_actual: i64 = row.get(3)?;
        let precio_compra: f64 = row.get(5)?;
        let precio_venta: f64 = row.get(6)?;
        let stock_minimo: i64 = row.get(4)?;

        Ok(ItemInventario {
            medicamento_id: row.get(0)?,
            nombre: row.get(1)?,
            codigo_barras: row.get(2)?,
            stock_actual,
            stock_minimo,
            precio_compra,
            precio_venta,
            valor_costo: stock_actual as f64 * precio_compra,
            valor_venta: stock_actual as f64 * precio_venta,
            bajo_minimo: stock_actual <= stock_minimo,
        })
    })?;

    let mut items = Vec::new();
    for row in rows {
        items.push(row?);
    }

    let resumen = ResumenInventario {
        total_items: items.len() as i64,
        total_unidades: items.iter().map(|i| i.stock_actual).sum(),
        valor_costo: items.iter().map(|i| i.valor_costo).sum(),
        valor_venta: items.iter().map(|i| i.valor_venta).sum(),
        items_bajo_minimo: items.iter().filter(|i| i.bajo_minimo).count() as i64,
    };

    Ok(ReporteInventario { items, resumen })
}

pub fn reporte_vencimientos(pool: &DbPool, dias: i64) -> AppResult<ReporteVencimientos> {
    let conn = pool.get()?;
    let mut stmt = conn.prepare(
        "SELECT l.medicamento_id, m.nombre, l.id, l.codigo_lote,
                l.cantidad_actual, l.fecha_vencimiento,
                CAST(julianday(l.fecha_vencimiento) - julianday(date('now')) AS INTEGER) AS dias,
                l.costo_unitario
         FROM lotes l
         JOIN medicamentos m ON m.id = l.medicamento_id
         WHERE l.cantidad_actual > 0
           AND julianday(l.fecha_vencimiento) <= julianday(date('now')) + ?1
         ORDER BY l.fecha_vencimiento ASC, m.nombre COLLATE NOCASE",
    )?;

    let rows = stmt.query_map([dias], |row| {
        let cantidad_actual: i64 = row.get(4)?;
        let costo_unitario: f64 = row.get(7)?;

        Ok(LoteVencimiento {
            medicamento_id: row.get(0)?,
            medicamento_nombre: row.get(1)?,
            lote_id: row.get(2)?,
            codigo_lote: row.get(3)?,
            cantidad_actual,
            fecha_vencimiento: row.get(5)?,
            dias_para_vencer: row.get(6)?,
            costo_unitario,
            valor: cantidad_actual as f64 * costo_unitario,
        })
    })?;

    let mut items = Vec::new();
    for row in rows {
        items.push(row?);
    }

    let resumen = ResumenVencimientos {
        total_lotes: items.len() as i64,
        lotes_vencidos: items.iter().filter(|i| i.dias_para_vencer < 0).count() as i64,
        lotes_por_vencer: items.iter().filter(|i| i.dias_para_vencer >= 0).count() as i64,
        unidades_en_riesgo: items.iter().map(|i| i.cantidad_actual).sum(),
        valor_en_riesgo: items.iter().map(|i| i.valor).sum(),
    };

    Ok(ReporteVencimientos {
        dias,
        items,
        resumen,
    })
}
