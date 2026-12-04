//! Repositorio de caja: apertura, movimientos, cierre/arqueo y reporte.

use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::db::{DbPool, sync_repo};
use crate::domain::caja as dominio_caja;
use crate::error::{AppError, AppResult};
use crate::models::{
    AbrirCajaInput, CajaMovimiento, CajaSesion, CajaSesionDetalle, MovimientoCajaInput, ReporteCaja,
};

const CAJA_COLUMNS: &str = "
    id, fecha_apertura, fecha_cierre, monto_inicial, monto_final_esperado,
    monto_final_real, diferencia, estado, notas
";

pub fn abrir(
    pool: &DbPool,
    input: &AbrirCajaInput,
    usuario_id: Option<i64>,
) -> AppResult<CajaSesion> {
    if input.monto_inicial < 0.0 {
        return Err(AppError::Validation(
            "el monto inicial no puede ser negativo".into(),
        ));
    }

    let mut conn = pool.get()?;
    let tx = conn.transaction()?;

    if obtener_abierta_conn(&tx)?.is_some() {
        return Err(AppError::Validation(
            "ya existe una caja abierta; ciérrala antes de abrir otra".into(),
        ));
    }

    tx.execute(
        "INSERT INTO caja_sesiones (monto_inicial, notas, usuario_id) VALUES (?1, ?2, ?3)",
        params![input.monto_inicial, input.notas.as_deref(), usuario_id],
    )?;
    let id = tx.last_insert_rowid();

    let sesion = get_conn(&tx, id)?
        .ok_or_else(|| AppError::Internal("no se pudo leer la caja recién abierta".into()))?;

    let payload = serde_json::to_string(&sesion)?;
    sync_repo::enqueue(&tx, "caja", id, "create", Some(&payload))?;

    tx.commit()?;
    Ok(sesion)
}

pub fn obtener_abierta(pool: &DbPool) -> AppResult<Option<CajaSesion>> {
    let conn = pool.get()?;
    obtener_abierta_conn(&conn)
}

pub fn registrar_movimiento(
    pool: &DbPool,
    input: &MovimientoCajaInput,
) -> AppResult<CajaSesionDetalle> {
    if !matches!(input.tipo.as_str(), "ingreso" | "egreso") {
        return Err(AppError::Validation(
            "el tipo de movimiento debe ser 'ingreso' o 'egreso'".into(),
        ));
    }
    if input.monto <= 0.0 {
        return Err(AppError::Validation(
            "el monto del movimiento debe ser mayor que cero".into(),
        ));
    }

    let mut conn = pool.get()?;
    let tx = conn.transaction()?;

    let sesion = get_conn(&tx, input.caja_sesion_id)?
        .ok_or_else(|| AppError::NotFound(format!("caja {}", input.caja_sesion_id)))?;
    if sesion.estado != "abierta" {
        return Err(AppError::Validation(
            "no se pueden registrar movimientos en una caja cerrada".into(),
        ));
    }

    tx.execute(
        "INSERT INTO caja_movimientos (caja_sesion_id, tipo, monto, descripcion, referencia)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            input.caja_sesion_id,
            input.tipo,
            input.monto,
            input.descripcion.as_deref(),
            input.referencia.as_deref(),
        ],
    )?;

    let detalle = detalle_conn(&tx, input.caja_sesion_id)?
        .ok_or_else(|| AppError::NotFound(format!("caja {}", input.caja_sesion_id)))?;

    tx.commit()?;
    Ok(detalle)
}

pub fn cerrar(pool: &DbPool, id: i64, monto_real: f64) -> AppResult<CajaSesionDetalle> {
    let mut conn = pool.get()?;
    let tx = conn.transaction()?;

    let sesion = get_conn(&tx, id)?.ok_or_else(|| AppError::NotFound(format!("caja {id}")))?;
    if sesion.estado != "abierta" {
        return Err(AppError::Validation("la caja ya está cerrada".into()));
    }

    dominio_caja::validar_cierre(sesion.monto_inicial, monto_real)
        .map_err(|err| AppError::Validation(err.to_string()))?;

    let movimientos = listar_movimientos_conn(&tx, id)?;
    let (ventas, ingresos, egresos) = sumar_movimientos(&movimientos);
    let esperado =
        dominio_caja::calcular_monto_esperado(sesion.monto_inicial, ventas, ingresos, egresos);
    let diferencia = dominio_caja::calcular_diferencia(esperado, monto_real);

    tx.execute(
        "UPDATE caja_sesiones SET
            fecha_cierre = datetime('now'),
            monto_final_esperado = ?2,
            monto_final_real = ?3,
            diferencia = ?4,
            estado = 'cerrada',
            updated_at = datetime('now')
         WHERE id = ?1",
        params![id, esperado, monto_real, diferencia],
    )?;

    let detalle = detalle_conn(&tx, id)?.ok_or_else(|| AppError::NotFound(format!("caja {id}")))?;

    let payload = serde_json::to_string(&detalle)?;
    sync_repo::enqueue(&tx, "caja", id, "update", Some(&payload))?;

    tx.commit()?;
    Ok(detalle)
}

pub fn listar_sesiones(pool: &DbPool, desde: &str, hasta: &str) -> AppResult<Vec<CajaSesion>> {
    let conn = pool.get()?;
    let sql = format!(
        "SELECT {CAJA_COLUMNS} FROM caja_sesiones
         WHERE date(fecha_apertura) BETWEEN ?1 AND ?2
         ORDER BY fecha_apertura DESC"
    );
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(params![desde, hasta], map_caja)?;

    let mut items = Vec::new();
    for row in rows {
        items.push(row?);
    }
    Ok(items)
}

pub fn detalle(pool: &DbPool, id: i64) -> AppResult<CajaSesionDetalle> {
    let conn = pool.get()?;
    detalle_conn(&conn, id)?.ok_or_else(|| AppError::NotFound(format!("caja {id}")))
}

pub fn reporte(pool: &DbPool, desde: &str, hasta: &str) -> AppResult<ReporteCaja> {
    let sesiones_base = listar_sesiones(pool, desde, hasta)?;
    let mut sesiones = Vec::with_capacity(sesiones_base.len());
    let mut total_ventas_efectivo = 0.0;
    let mut total_ingresos = 0.0;
    let mut total_egresos = 0.0;
    let mut total_diferencia = 0.0;

    for base in sesiones_base {
        let detalle = detalle(pool, base.id)?;
        total_ventas_efectivo += detalle.ventas_efectivo;
        total_ingresos += detalle.ingresos;
        total_egresos += detalle.egresos;
        total_diferencia += detalle.diferencia.unwrap_or(0.0);
        sesiones.push(detalle);
    }

    Ok(ReporteCaja {
        desde: desde.to_string(),
        hasta: hasta.to_string(),
        sesiones,
        total_ventas_efectivo,
        total_ingresos,
        total_egresos,
        total_diferencia,
    })
}

fn obtener_abierta_conn(conn: &Connection) -> AppResult<Option<CajaSesion>> {
    let sql = format!(
        "SELECT {CAJA_COLUMNS} FROM caja_sesiones WHERE estado = 'abierta'
         ORDER BY fecha_apertura DESC LIMIT 1"
    );
    Ok(conn.query_row(&sql, [], map_caja).optional()?)
}

fn get_conn(conn: &Connection, id: i64) -> AppResult<Option<CajaSesion>> {
    let sql = format!("SELECT {CAJA_COLUMNS} FROM caja_sesiones WHERE id = ?1");
    Ok(conn.query_row(&sql, [id], map_caja).optional()?)
}

fn detalle_conn(conn: &Connection, id: i64) -> AppResult<Option<CajaSesionDetalle>> {
    let Some(sesion) = get_conn(conn, id)? else {
        return Ok(None);
    };

    let movimientos = listar_movimientos_conn(conn, id)?;
    let (ventas_efectivo, ingresos, egresos) = sumar_movimientos(&movimientos);
    let monto_esperado = dominio_caja::calcular_monto_esperado(
        sesion.monto_inicial,
        ventas_efectivo,
        ingresos,
        egresos,
    );

    Ok(Some(CajaSesionDetalle {
        id: sesion.id,
        fecha_apertura: sesion.fecha_apertura,
        fecha_cierre: sesion.fecha_cierre,
        monto_inicial: sesion.monto_inicial,
        ventas_efectivo,
        ingresos,
        egresos,
        monto_esperado,
        monto_real: sesion.monto_final_real,
        diferencia: sesion.diferencia,
        estado: sesion.estado,
        notas: sesion.notas,
        movimientos,
    }))
}

fn listar_movimientos_conn(conn: &Connection, caja_id: i64) -> AppResult<Vec<CajaMovimiento>> {
    let mut stmt = conn.prepare(
        "SELECT id, tipo, monto, descripcion, referencia, created_at
         FROM caja_movimientos
         WHERE caja_sesion_id = ?1
         ORDER BY created_at ASC, id ASC",
    )?;
    let rows = stmt.query_map([caja_id], |row| {
        Ok(CajaMovimiento {
            id: row.get(0)?,
            tipo: row.get(1)?,
            monto: row.get(2)?,
            descripcion: row.get(3)?,
            referencia: row.get(4)?,
            created_at: row.get(5)?,
        })
    })?;

    let mut items = Vec::new();
    for row in rows {
        items.push(row?);
    }
    Ok(items)
}

fn sumar_movimientos(movimientos: &[CajaMovimiento]) -> (f64, f64, f64) {
    let mut ventas = 0.0;
    let mut ingresos = 0.0;
    let mut egresos = 0.0;

    for mov in movimientos {
        match mov.tipo.as_str() {
            "venta" => ventas += mov.monto,
            "ingreso" => ingresos += mov.monto,
            "egreso" => egresos += mov.monto,
            _ => {}
        }
    }

    (ventas, ingresos, egresos)
}

fn map_caja(row: &Row<'_>) -> rusqlite::Result<CajaSesion> {
    Ok(CajaSesion {
        id: row.get(0)?,
        fecha_apertura: row.get(1)?,
        fecha_cierre: row.get(2)?,
        monto_inicial: row.get(3)?,
        monto_final_esperado: row.get(4)?,
        monto_final_real: row.get(5)?,
        diferencia: row.get(6)?,
        estado: row.get(7)?,
        notas: row.get(8)?,
    })
}
