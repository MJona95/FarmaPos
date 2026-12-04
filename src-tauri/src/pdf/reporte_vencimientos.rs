//! Reporte A4 de vencimientos por lote (FEFO).

use crate::models::{ConfigEmpresa, ReporteVencimientos};
use crate::pdf::layout::{
    ALTO_A4, ANCHO_A4, Alineacion, MARGEN_A4, ReportBuilder, encabezado_reporte, fila_reporte,
    moneda, truncar,
};

const PRODUCTO: f32 = 15.0;
const LOTE: f32 = 82.0;
const CANTIDAD: f32 = 112.0;
const VENCE: f32 = 140.0;
const DIAS: f32 = 162.0;
const VALOR: f32 = 195.0;

pub fn render(reporte: &ReporteVencimientos, config: &ConfigEmpresa) -> Vec<u8> {
    let mut builder = ReportBuilder::new("Reporte de vencimientos", ANCHO_A4, ALTO_A4, MARGEN_A4);
    let simbolo = config.moneda.as_str();

    encabezado_reporte(
        builder.page(),
        config,
        "Reporte de vencimientos (FEFO)",
        &format!(
            "Lotes con stock que vencen en los próximos {} días (incluye vencidos)",
            reporte.dias
        ),
    );

    {
        let page = builder.page();
        page.texto(PRODUCTO, "Resumen", 10.5, true);
        page.avanzar(6.0);
    }

    resumen(
        &mut builder,
        "Lotes en riesgo",
        &reporte.resumen.total_lotes.to_string(),
        false,
    );
    resumen(
        &mut builder,
        "Lotes vencidos",
        &reporte.resumen.lotes_vencidos.to_string(),
        false,
    );
    resumen(
        &mut builder,
        "Lotes por vencer",
        &reporte.resumen.lotes_por_vencer.to_string(),
        false,
    );
    resumen(
        &mut builder,
        "Unidades en riesgo",
        &reporte.resumen.unidades_en_riesgo.to_string(),
        false,
    );
    resumen(
        &mut builder,
        "Valor en riesgo",
        &moneda(reporte.resumen.valor_en_riesgo, simbolo),
        true,
    );

    builder.asegurar(14.0);
    {
        let page = builder.page();
        page.avanzar(3.0);
        page.texto(PRODUCTO, "Detalle por lote", 10.5, true);
        page.avanzar(6.0);
    }

    encabezado_tabla(&mut builder);

    if reporte.items.is_empty() {
        nota(
            &mut builder,
            "No hay lotes próximos a vencer en el rango indicado.",
        );
    } else {
        for lote in &reporte.items {
            let codigo = lote.codigo_lote.clone().unwrap_or_else(|| "-".into());
            let dias = if lote.dias_para_vencer < 0 {
                format!("{} (vencido)", lote.dias_para_vencer)
            } else {
                lote.dias_para_vencer.to_string()
            };

            fila_reporte(
                &mut builder,
                &[
                    (
                        PRODUCTO,
                        truncar(&lote.medicamento_nombre, 40),
                        Alineacion::Izquierda,
                    ),
                    (LOTE, codigo, Alineacion::Izquierda),
                    (
                        CANTIDAD,
                        lote.cantidad_actual.to_string(),
                        Alineacion::Derecha,
                    ),
                    (VENCE, lote.fecha_vencimiento.clone(), Alineacion::Izquierda),
                    (DIAS, dias, Alineacion::Derecha),
                    (VALOR, moneda(lote.valor, simbolo), Alineacion::Derecha),
                ],
                8.5,
                false,
                5.2,
            );
        }
    }

    builder.finalizar()
}

fn resumen(builder: &mut ReportBuilder, etiqueta: &str, valor: &str, bold: bool) {
    fila_reporte(
        builder,
        &[
            (PRODUCTO, etiqueta.to_string(), Alineacion::Izquierda),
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
            (PRODUCTO, "Producto".to_string(), Alineacion::Izquierda),
            (LOTE, "Lote".to_string(), Alineacion::Izquierda),
            (CANTIDAD, "Cant.".to_string(), Alineacion::Derecha),
            (VENCE, "Vence".to_string(), Alineacion::Izquierda),
            (DIAS, "Días".to_string(), Alineacion::Derecha),
            (VALOR, "Valor".to_string(), Alineacion::Derecha),
        ],
        8.5,
        true,
        6.0,
    );
    builder.page().linea(PRODUCTO, VALOR, 0.4);
    builder.page().avanzar(2.0);
}

fn nota(builder: &mut ReportBuilder, texto: &str) {
    builder.asegurar(8.0);
    let page = builder.page();
    page.texto(PRODUCTO, texto, 9.0, false);
    page.avanzar(6.0);
}
