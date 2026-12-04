//! Repositorio de catálogo, lotes y alertas de inventario.

use std::collections::HashMap;

use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::db::{DbPool, farmacos_repo, sync_repo};
use crate::error::{AppError, AppResult};
use crate::models::{Lote, LoteDetalle, Medicamento, MedicamentoFarmaco, MedicamentoInput};

/// Columnas de medicamento + stock calculado. Mantener el orden alineado con
/// `map_medicamento`.
const MEDICAMENTO_COLUMNS: &str = "
    m.id, m.codigo_barras, m.nombre, m.principio_activo, m.presentacion,
    m.concentracion, m.laboratorio, m.proveedor_id, m.precio_compra,
    m.precio_venta, m.stock_minimo, m.requiere_receta, m.activo,
    COALESCE((SELECT SUM(l.cantidad_actual) FROM lotes l
              WHERE l.medicamento_id = m.id AND l.cantidad_actual > 0), 0) AS stock_actual,
    m.created_at, m.updated_at
";

pub fn listar_medicamentos(
    pool: &DbPool,
    busqueda: Option<&str>,
    solo_activos: bool,
) -> AppResult<Vec<Medicamento>> {
    let conn = pool.get()?;
    let sql = format!(
        "SELECT {MEDICAMENTO_COLUMNS}
         FROM medicamentos m
         WHERE (?1 = 0 OR m.activo = 1)
           AND (?2 IS NULL
                OR m.nombre LIKE '%' || ?2 || '%'
                OR m.codigo_barras LIKE '%' || ?2 || '%'
                OR m.principio_activo LIKE '%' || ?2 || '%'
                OR EXISTS (
                    SELECT 1
                    FROM medicamento_farmaco mf
                    JOIN farmacos f ON f.id = mf.farmaco_id
                    WHERE mf.medicamento_id = m.id
                      AND f.nombre LIKE '%' || ?2 || '%'
                ))
         ORDER BY m.nombre COLLATE NOCASE"
    );

    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(params![solo_activos as i64, busqueda], map_medicamento)?;

    let mut items = Vec::new();
    for row in rows {
        items.push(row?);
    }
    cargar_componentes(&conn, &mut items)?;
    Ok(items)
}

pub fn obtener_medicamento(pool: &DbPool, id: i64) -> AppResult<Medicamento> {
    let conn = pool.get()?;
    get_medicamento_conn(&conn, id)?.ok_or_else(|| AppError::NotFound(format!("medicamento {id}")))
}

pub fn buscar_por_codigo(pool: &DbPool, codigo: &str) -> AppResult<Option<Medicamento>> {
    let conn = pool.get()?;
    let sql = format!(
        "SELECT {MEDICAMENTO_COLUMNS} FROM medicamentos m WHERE m.codigo_barras = ?1 LIMIT 1"
    );
    let mut med = conn.query_row(&sql, [codigo], map_medicamento).optional()?;
    if let Some(medicamento) = med.as_mut() {
        medicamento.componentes =
            farmacos_repo::listar_por_medicamento_conn(&conn, medicamento.id)?;
    }
    Ok(med)
}

pub fn crear_medicamento(pool: &DbPool, input: &MedicamentoInput) -> AppResult<Medicamento> {
    let mut conn = pool.get()?;
    let tx = conn.transaction()?;

    tx.execute(
        "INSERT INTO medicamentos (
            codigo_barras, nombre, principio_activo, presentacion, concentracion,
            laboratorio, proveedor_id, precio_compra, precio_venta, stock_minimo,
            requiere_receta, activo
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        params![
            input.codigo_barras.as_deref(),
            input.nombre,
            input.principio_activo.as_deref(),
            input.presentacion.as_deref(),
            input.concentracion.as_deref(),
            input.laboratorio.as_deref(),
            input.proveedor_id,
            input.precio_compra.unwrap_or(0.0),
            input.precio_venta.unwrap_or(0.0),
            input.stock_minimo.unwrap_or(0),
            input.requiere_receta.unwrap_or(false) as i64,
            input.activo.unwrap_or(true) as i64,
        ],
    )?;

    let id = tx.last_insert_rowid();
    farmacos_repo::sincronizar_componentes(&tx, id, &input.componentes)?;
    actualizar_resumen_legado(&tx, id)?;

    let med = get_medicamento_conn(&tx, id)?
        .ok_or_else(|| AppError::Internal("no se pudo leer el medicamento recién creado".into()))?;

    let payload = serde_json::to_string(&med)?;
    sync_repo::enqueue(&tx, "medicamento", id, "create", Some(&payload))?;

    tx.commit()?;
    Ok(med)
}

pub fn actualizar_medicamento(
    pool: &DbPool,
    id: i64,
    input: &MedicamentoInput,
) -> AppResult<Medicamento> {
    let mut conn = pool.get()?;
    let tx = conn.transaction()?;

    if get_medicamento_conn(&tx, id)?.is_none() {
        return Err(AppError::NotFound(format!("medicamento {id}")));
    }

    tx.execute(
        "UPDATE medicamentos SET
            codigo_barras    = COALESCE(?1, codigo_barras),
            nombre           = ?2,
            principio_activo = COALESCE(?3, principio_activo),
            presentacion     = COALESCE(?4, presentacion),
            concentracion    = COALESCE(?5, concentracion),
            laboratorio      = COALESCE(?6, laboratorio),
            proveedor_id     = COALESCE(?7, proveedor_id),
            precio_compra    = COALESCE(?8, precio_compra),
            precio_venta     = COALESCE(?9, precio_venta),
            stock_minimo     = COALESCE(?10, stock_minimo),
            requiere_receta  = COALESCE(?11, requiere_receta),
            activo           = COALESCE(?12, activo),
            updated_at       = datetime('now')
         WHERE id = ?13",
        params![
            input.codigo_barras.as_deref(),
            input.nombre,
            input.principio_activo.as_deref(),
            input.presentacion.as_deref(),
            input.concentracion.as_deref(),
            input.laboratorio.as_deref(),
            input.proveedor_id,
            input.precio_compra,
            input.precio_venta,
            input.stock_minimo,
            input.requiere_receta.map(|b| b as i64),
            input.activo.map(|b| b as i64),
            id,
        ],
    )?;

    farmacos_repo::sincronizar_componentes(&tx, id, &input.componentes)?;
    actualizar_resumen_legado(&tx, id)?;

    let med = get_medicamento_conn(&tx, id)?
        .ok_or_else(|| AppError::NotFound(format!("medicamento {id}")))?;

    let payload = serde_json::to_string(&med)?;
    sync_repo::enqueue(&tx, "medicamento", id, "update", Some(&payload))?;

    tx.commit()?;
    Ok(med)
}

pub fn listar_lotes(pool: &DbPool, medicamento_id: i64) -> AppResult<Vec<Lote>> {
    let conn = pool.get()?;
    let mut stmt = conn.prepare(
        "SELECT id, medicamento_id, compra_id, codigo_lote, cantidad_inicial,
                cantidad_actual, costo_unitario, fecha_vencimiento, fecha_ingreso,
                created_at, updated_at
         FROM lotes
         WHERE medicamento_id = ?1
         ORDER BY fecha_vencimiento ASC",
    )?;

    let rows = stmt.query_map([medicamento_id], map_lote)?;
    let mut items = Vec::new();
    for row in rows {
        items.push(row?);
    }
    Ok(items)
}

/// Lotes con stock disponible que vencen dentro de `dias` (incluye vencidos).
pub fn lotes_por_vencer(pool: &DbPool, dias: i64) -> AppResult<Vec<LoteDetalle>> {
    let conn = pool.get()?;
    let mut stmt = conn.prepare(
        "SELECT l.id, l.medicamento_id, m.nombre, l.codigo_lote, l.cantidad_actual,
                l.fecha_vencimiento,
                CAST(julianday(l.fecha_vencimiento) - julianday(date('now')) AS INTEGER)
         FROM lotes l
         JOIN medicamentos m ON m.id = l.medicamento_id
         WHERE l.cantidad_actual > 0
           AND julianday(l.fecha_vencimiento) <= julianday(date('now')) + ?1
         ORDER BY l.fecha_vencimiento ASC",
    )?;

    let rows = stmt.query_map([dias], |row| {
        Ok(LoteDetalle {
            id: row.get(0)?,
            medicamento_id: row.get(1)?,
            medicamento_nombre: row.get(2)?,
            codigo_lote: row.get(3)?,
            cantidad_actual: row.get(4)?,
            fecha_vencimiento: row.get(5)?,
            dias_para_vencer: row.get(6)?,
        })
    })?;

    let mut items = Vec::new();
    for row in rows {
        items.push(row?);
    }
    Ok(items)
}

/// Medicamentos activos cuyo stock total está en o por debajo del mínimo.
pub fn stock_bajo(pool: &DbPool) -> AppResult<Vec<Medicamento>> {
    let conn = pool.get()?;
    let sql = format!(
        "SELECT {MEDICAMENTO_COLUMNS}
         FROM medicamentos m
         WHERE m.activo = 1
           AND COALESCE((SELECT SUM(l.cantidad_actual) FROM lotes l
                         WHERE l.medicamento_id = m.id AND l.cantidad_actual > 0), 0)
               <= m.stock_minimo
         ORDER BY m.nombre COLLATE NOCASE"
    );

    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map([], map_medicamento)?;

    let mut items = Vec::new();
    for row in rows {
        items.push(row?);
    }
    cargar_componentes(&conn, &mut items)?;
    Ok(items)
}

fn get_medicamento_conn(conn: &Connection, id: i64) -> AppResult<Option<Medicamento>> {
    let sql = format!("SELECT {MEDICAMENTO_COLUMNS} FROM medicamentos m WHERE m.id = ?1");
    let mut med = conn.query_row(&sql, [id], map_medicamento).optional()?;
    if let Some(medicamento) = med.as_mut() {
        medicamento.componentes = farmacos_repo::listar_por_medicamento_conn(conn, medicamento.id)?;
    }
    Ok(med)
}

fn actualizar_resumen_legado(conn: &Connection, id: i64) -> AppResult<()> {
    let (principio, concentracion) = farmacos_repo::resumen_componentes(conn, id)?;
    if principio.is_none() && concentracion.is_none() {
        return Ok(());
    }
    conn.execute(
        "UPDATE medicamentos
         SET principio_activo = ?2, concentracion = ?3
         WHERE id = ?1",
        params![id, principio, concentracion],
    )?;
    Ok(())
}

fn cargar_componentes(conn: &Connection, items: &mut [Medicamento]) -> AppResult<()> {
    if items.is_empty() {
        return Ok(());
    }

    let ids = items
        .iter()
        .map(|medicamento| medicamento.id.to_string())
        .collect::<Vec<_>>()
        .join(",");

    let sql = format!(
        "SELECT mf.id, mf.medicamento_id, mf.farmaco_id, f.nombre,
                mf.concentracion, mf.orden
         FROM medicamento_farmaco mf
         JOIN farmacos f ON f.id = mf.farmaco_id
         WHERE mf.medicamento_id IN ({ids})
         ORDER BY mf.medicamento_id ASC, mf.orden ASC, mf.id ASC"
    );

    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map([], map_componente)?;

    let mut por_medicamento: HashMap<i64, Vec<MedicamentoFarmaco>> = HashMap::new();
    for row in rows {
        let componente = row?;
        por_medicamento
            .entry(componente.medicamento_id)
            .or_default()
            .push(componente);
    }

    for medicamento in items {
        medicamento.componentes = por_medicamento.remove(&medicamento.id).unwrap_or_default();
    }

    Ok(())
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

fn map_medicamento(row: &Row<'_>) -> rusqlite::Result<Medicamento> {
    Ok(Medicamento {
        id: row.get(0)?,
        codigo_barras: row.get(1)?,
        nombre: row.get(2)?,
        principio_activo: row.get(3)?,
        presentacion: row.get(4)?,
        concentracion: row.get(5)?,
        laboratorio: row.get(6)?,
        proveedor_id: row.get(7)?,
        precio_compra: row.get(8)?,
        precio_venta: row.get(9)?,
        stock_minimo: row.get(10)?,
        requiere_receta: row.get(11)?,
        activo: row.get(12)?,
        stock_actual: row.get(13)?,
        componentes: Vec::new(),
        created_at: row.get(14)?,
        updated_at: row.get(15)?,
    })
}

fn map_lote(row: &Row<'_>) -> rusqlite::Result<Lote> {
    Ok(Lote {
        id: row.get(0)?,
        medicamento_id: row.get(1)?,
        compra_id: row.get(2)?,
        codigo_lote: row.get(3)?,
        cantidad_inicial: row.get(4)?,
        cantidad_actual: row.get(5)?,
        costo_unitario: row.get(6)?,
        fecha_vencimiento: row.get(7)?,
        fecha_ingreso: row.get(8)?,
        created_at: row.get(9)?,
        updated_at: row.get(10)?,
    })
}
