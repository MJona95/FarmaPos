//! Reporte A4 de ventas por rango de fechas.

use crate::models::{ConfigEmpresa, ReporteVentas};
use crate::pdf::layout::{
    ALTO_A4, ANCHO_A4, Alineacion, MARGEN_A4, ReportBuilder, encabezado_reporte, fila_reporte,
    moneda, truncar,
};

const IZQ: f32 = 15.0;
const DER: f32 = 195.0;
const CENTRO_DER: f32 = 150.0;

pub fn render(reporte: &ReporteVentas, config: &ConfigEmpresa) -> Vec<u8> {
    let mut builder = ReportBuilder::new("Reporte de ventas", ANCHO_A4, ALTO_A4, MARGEN_A4);
    let simbolo = config.moneda.as_str();

    encabezado_reporte(
        builder.page(),
        config,
        "Reporte de ventas",
        &format!("Período: {} al {}", reporte.desde, reporte.hasta),
    );

    {
        let page = builder.page();
        page.texto(IZQ, "Resumen del período", 10.5, true);
        page.avanzar(6.0);
    }

    resumen(
        &mut builder,
        "Tickets emitidos",
        &reporte.cantidad_tickets.to_string(),
        false,
    );
    resumen(
        &mut builder,
        "Total vendido",
        &moneda(reporte.total_ventas, simbolo),
        true,
    );
    resumen(
        &mut builder,
        "Ticket promedio",
        &moneda(reporte.ticket_promedio, simbolo),
        false,
    );
    resumen(
        &mut builder,
        "Subtotal",
        &moneda(reporte.subtotal, simbolo),
        false,
    );
    resumen(
        &mut builder,
        "Impuesto",
        &moneda(reporte.impuesto, simbolo),
        false,
    );
    resumen(
        &mut builder,
        "Descuentos",
        &moneda(reporte.descuento, simbolo),
        false,
    );
    resumen(
        &mut builder,
        "Ventas anuladas",
        &format!(
            "{} ({})",
            reporte.cantidad_anuladas,
            moneda(reporte.total_anuladas, simbolo)
        ),
        false,
    );

    builder.asegurar(14.0);
    {
        let page = builder.page();
        page.avanzar(3.0);
        page.texto(IZQ, "Desglose por método de pago", 10.5, true);
        page.avanzar(6.0);
    }
    encabezado_tabla(
        &mut builder,
        &[
            (IZQ, "Método".to_string(), Alineacion::Izquierda),
            (CENTRO_DER, "Tickets".to_string(), Alineacion::Derecha),
            (DER, "Total".to_string(), Alineacion::Derecha),
        ],
    );

    if reporte.por_metodo_pago.is_empty() {
        nota(&mut builder, "Sin ventas en el período.");
    } else {
        for metodo in &reporte.por_metodo_pago {
            fila_reporte(
                &mut builder,
                &[
                    (IZQ, metodo.metodo_pago.clone(), Alineacion::Izquierda),
                    (CENTRO_DER, metodo.cantidad.to_string(), Alineacion::Derecha),
                    (DER, moneda(metodo.total, simbolo), Alineacion::Derecha),
                ],
                9.0,
                false,
                5.5,
            );
        }
    }

    builder.asegurar(20.0);
    {
        let page = builder.page();
        page.avanzar(4.0);
        page.texto(IZQ, "Productos más vendidos", 10.5, true);
        page.avanzar(6.0);
    }
    encabezado_tabla(
        &mut builder,
        &[
            (IZQ, "Producto".to_string(), Alineacion::Izquierda),
            (CENTRO_DER, "Cantidad".to_string(), Alineacion::Derecha),
            (DER, "Total".to_string(), Alineacion::Derecha),
        ],
    );

    if reporte.top_productos.is_empty() {
        nota(&mut builder, "Sin productos vendidos en el período.");
    } else {
        for producto in &reporte.top_productos {
            fila_reporte(
                &mut builder,
                &[
                    (IZQ, truncar(&producto.nombre, 70), Alineacion::Izquierda),
                    (
                        CENTRO_DER,
                        producto.cantidad.to_string(),
                        Alineacion::Derecha,
                    ),
                    (DER, moneda(producto.total, simbolo), Alineacion::Derecha),
                ],
                9.0,
                false,
                5.5,
            );
        }
    }

    builder.finalizar()
}

fn resumen(builder: &mut ReportBuilder, etiqueta: &str, valor: &str, bold: bool) {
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

fn encabezado_tabla(builder: &mut ReportBuilder, celdas: &[(f32, String, Alineacion)]) {
    fila_reporte(builder, celdas, 9.0, true, 6.0);
    builder.page().linea(IZQ, DER, 0.4);
    builder.page().avanzar(2.0);
}

fn nota(builder: &mut ReportBuilder, texto: &str) {
    builder.asegurar(8.0);
    let page = builder.page();
    page.texto(IZQ, texto, 9.0, false);
    page.avanzar(6.0);
}
