//! Reporte A4 de caja / arqueo por sesión.

use crate::models::{ConfigEmpresa, ReporteCaja};
use crate::pdf::layout::{
    ALTO_A4, ANCHO_A4, Alineacion, MARGEN_A4, ReportBuilder, encabezado_reporte, fila_reporte,
    moneda,
};

const IZQ: f32 = 15.0;
const MEDIO: f32 = 120.0;
const DER: f32 = 195.0;

pub fn render(reporte: &ReporteCaja, config: &ConfigEmpresa) -> Vec<u8> {
    let mut builder = ReportBuilder::new("Reporte de caja", ANCHO_A4, ALTO_A4, MARGEN_A4);
    let simbolo = config.moneda.as_str();

    encabezado_reporte(
        builder.page(),
        config,
        "Reporte de caja",
        &format!("Período: {} al {}", reporte.desde, reporte.hasta),
    );

    {
        let page = builder.page();
        page.texto(IZQ, "Totales del período", 10.5, true);
        page.avanzar(6.0);
    }

    campo(
        &mut builder,
        "Ventas en efectivo",
        &moneda(reporte.total_ventas_efectivo, simbolo),
        false,
    );
    campo(
        &mut builder,
        "Ingresos",
        &moneda(reporte.total_ingresos, simbolo),
        false,
    );
    campo(
        &mut builder,
        "Egresos",
        &moneda(reporte.total_egresos, simbolo),
        false,
    );
    campo(
        &mut builder,
        "Diferencia acumulada",
        &moneda(reporte.total_diferencia, simbolo),
        true,
    );

    if reporte.sesiones.is_empty() {
        builder.asegurar(12.0);
        let page = builder.page();
        page.avanzar(4.0);
        page.texto(IZQ, "No hay sesiones de caja en el período.", 9.0, false);
    } else {
        for sesion in &reporte.sesiones {
            builder.asegurar(60.0);
            {
                let page = builder.page();
                page.avanzar(5.0);
                page.texto(
                    IZQ,
                    &format!("Caja #{} — {}", sesion.id, sesion.estado.to_uppercase()),
                    11.0,
                    true,
                );
                page.avanzar(6.5);
            }

            campo(&mut builder, "Apertura", &sesion.fecha_apertura, false);
            let cierre = sesion.fecha_cierre.clone().unwrap_or_else(|| "—".into());
            campo(&mut builder, "Cierre", &cierre, false);
            campo(
                &mut builder,
                "Monto inicial",
                &moneda(sesion.monto_inicial, simbolo),
                false,
            );
            campo(
                &mut builder,
                "Ventas en efectivo",
                &moneda(sesion.ventas_efectivo, simbolo),
                false,
            );
            campo(
                &mut builder,
                "Ingresos",
                &moneda(sesion.ingresos, simbolo),
                false,
            );
            campo(
                &mut builder,
                "Egresos",
                &moneda(sesion.egresos, simbolo),
                false,
            );
            campo(
                &mut builder,
                "Monto esperado",
                &moneda(sesion.monto_esperado, simbolo),
                false,
            );
            if let Some(real) = sesion.monto_real {
                campo(&mut builder, "Monto real", &moneda(real, simbolo), false);
            }
            if let Some(diferencia) = sesion.diferencia {
                campo(
                    &mut builder,
                    "Diferencia",
                    &moneda(diferencia, simbolo),
                    true,
                );
            }
            if let Some(notas) = &sesion.notas {
                if !notas.trim().is_empty() {
                    campo(&mut builder, "Notas", notas, false);
                }
            }

            if !sesion.movimientos.is_empty() {
                builder.asegurar(14.0);
                {
                    let page = builder.page();
                    page.avanzar(3.0);
                    page.texto(IZQ, "Movimientos", 9.5, true);
                    page.avanzar(5.5);
                }
                encabezado_tabla(&mut builder);

                for mov in &sesion.movimientos {
                    let fecha = mov.created_at.get(0..16).unwrap_or(&mov.created_at);
                    fila_reporte(
                        &mut builder,
                        &[
                            (IZQ, mov.tipo.clone(), Alineacion::Izquierda),
                            (
                                MEDIO - 60.0,
                                mov.descripcion.clone().unwrap_or_else(|| "-".into()),
                                Alineacion::Izquierda,
                            ),
                            (MEDIO, fecha.to_string(), Alineacion::Izquierda),
                            (DER, moneda(mov.monto, simbolo), Alineacion::Derecha),
                        ],
                        8.5,
                        false,
                        5.2,
                    );
                }
            }

            builder.page().avanzar(3.0);
        }
    }

    builder.finalizar()
}

fn campo(builder: &mut ReportBuilder, etiqueta: &str, valor: &str, bold: bool) {
    fila_reporte(
        builder,
        &[
            (IZQ, etiqueta.to_string(), Alineacion::Izquierda),
            (110.0, valor.to_string(), Alineacion::Derecha),
        ],
        if bold { 10.0 } else { 9.0 },
        bold,
        5.5,
    );
}

fn encabezado_tabla(builder: &mut ReportBuilder) {
    fila_reporte(
        builder,
        &[
            (IZQ, "Tipo".to_string(), Alineacion::Izquierda),
            (
                MEDIO - 60.0,
                "Descripción".to_string(),
                Alineacion::Izquierda,
            ),
            (MEDIO, "Fecha".to_string(), Alineacion::Izquierda),
            (DER, "Monto".to_string(), Alineacion::Derecha),
        ],
        8.5,
        true,
        6.0,
    );
    builder.page().linea(IZQ, DER, 0.4);
    builder.page().avanzar(2.0);
}
