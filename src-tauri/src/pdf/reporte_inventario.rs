//! Reporte A4 de inventario y stock bajo mínimo.

use crate::models::{ConfigEmpresa, ReporteInventario};
use crate::pdf::layout::{
    ALTO_A4, ANCHO_A4, Alineacion, MARGEN_A4, ReportBuilder, encabezado_reporte, fila_reporte,
    moneda, truncar,
};

const CODIGO: f32 = 15.0;
const NOMBRE: f32 = 45.0;
const STOCK: f32 = 128.0;
const MINIMO: f32 = 145.0;
const COSTO: f32 = 170.0;
const VENTA: f32 = 195.0;

pub fn render(reporte: &ReporteInventario, config: &ConfigEmpresa) -> Vec<u8> {
    let mut builder = ReportBuilder::new("Reporte de inventario", ANCHO_A4, ALTO_A4, MARGEN_A4);
    let simbolo = config.moneda.as_str();

    encabezado_reporte(
        builder.page(),
        config,
        "Reporte de inventario",
        "Existencias actuales y valorización",
    );

    {
        let page = builder.page();
        page.texto(CODIGO, "Resumen", 10.5, true);
        page.avanzar(6.0);
    }

    resumen(
        &mut builder,
        "Productos activos",
        &reporte.resumen.total_items.to_string(),
        false,
    );
    resumen(
        &mut builder,
        "Unidades en stock",
        &reporte.resumen.total_unidades.to_string(),
        false,
    );
    resumen(
        &mut builder,
        "Valor a costo",
        &moneda(reporte.resumen.valor_costo, simbolo),
        false,
    );
    resumen(
        &mut builder,
        "Valor a venta",
        &moneda(reporte.resumen.valor_venta, simbolo),
        true,
    );
    resumen(
        &mut builder,
        "Productos bajo mínimo",
        &reporte.resumen.items_bajo_minimo.to_string(),
        false,
    );

    builder.asegurar(14.0);
    {
        let page = builder.page();
        page.avanzar(3.0);
        page.texto(CODIGO, "Detalle por producto", 10.5, true);
        page.avanzar(6.0);
    }

    encabezado_tabla(&mut builder);

    if reporte.items.is_empty() {
        nota(&mut builder, "No hay productos activos.");
    } else {
        for item in &reporte.items {
            let nombre = if item.bajo_minimo {
                truncar(&format!("{} *", item.nombre), 48)
            } else {
                truncar(&item.nombre, 48)
            };
            let codigo = item.codigo_barras.clone().unwrap_or_else(|| "-".into());

            fila_reporte(
                &mut builder,
                &[
                    (CODIGO, codigo, Alineacion::Izquierda),
                    (NOMBRE, nombre, Alineacion::Izquierda),
                    (STOCK, item.stock_actual.to_string(), Alineacion::Derecha),
                    (MINIMO, item.stock_minimo.to_string(), Alineacion::Derecha),
                    (
                        COSTO,
                        moneda(item.valor_costo, simbolo),
                        Alineacion::Derecha,
                    ),
                    (
                        VENTA,
                        moneda(item.valor_venta, simbolo),
                        Alineacion::Derecha,
                    ),
                ],
                8.5,
                false,
                5.2,
            );
        }
    }

    builder.asegurar(10.0);
    {
        let page = builder.page();
        page.avanzar(3.0);
        page.texto(
            CODIGO,
            "* Producto con stock igual o por debajo del mínimo.",
            8.0,
            false,
        );
    }

    builder.finalizar()
}

fn resumen(builder: &mut ReportBuilder, etiqueta: &str, valor: &str, bold: bool) {
    fila_reporte(
        builder,
        &[
            (CODIGO, etiqueta.to_string(), Alineacion::Izquierda),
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
            (CODIGO, "Código".to_string(), Alineacion::Izquierda),
            (NOMBRE, "Producto".to_string(), Alineacion::Izquierda),
            (STOCK, "Stock".to_string(), Alineacion::Derecha),
            (MINIMO, "Mín.".to_string(), Alineacion::Derecha),
            (COSTO, "V. costo".to_string(), Alineacion::Derecha),
            (VENTA, "V. venta".to_string(), Alineacion::Derecha),
        ],
        8.5,
        true,
        6.0,
    );
    builder.page().linea(CODIGO, VENTA, 0.4);
    builder.page().avanzar(2.0);
}

fn nota(builder: &mut ReportBuilder, texto: &str) {
    builder.asegurar(8.0);
    let page = builder.page();
    page.texto(CODIGO, texto, 9.0, false);
    page.avanzar(6.0);
}
