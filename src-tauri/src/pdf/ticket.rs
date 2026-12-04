//! Ticket de venta en PDF, ancho 80 mm (impresora térmica).

use crate::models::{ConfigEmpresa, VentaDetalle};
use crate::pdf::layout::{ReportBuilder, caracteres_por_linea, envolver, moneda};

const ANCHO: f32 = 80.0;
const MARGEN: f32 = 4.0;

pub fn render_ticket(venta: &VentaDetalle, config: &ConfigEmpresa) -> Vec<u8> {
    let altura = (60.0 + venta.items.len() as f32 * 10.0 + 70.0).max(140.0);
    let mut builder = ReportBuilder::new("Ticket de venta", ANCHO, altura, MARGEN);
    let simbolo = config.moneda.as_str();
    let ancho_util = ANCHO - MARGEN * 2.0;

    {
        let page = builder.page();

        page.texto_centro(&config.nombre, 12.0, true);
        page.avanzar(6.0);

        if !config.direccion.trim().is_empty() {
            for linea in envolver(&config.direccion, caracteres_por_linea(ancho_util, 7.0)) {
                page.texto_centro(&linea, 7.0, false);
                page.avanzar(3.4);
            }
        }
        if !config.telefono.trim().is_empty() {
            page.texto_centro(&format!("Tel: {}", config.telefono), 7.0, false);
            page.avanzar(3.4);
        }
        if !config.identificacion.trim().is_empty() {
            page.texto_centro(&format!("RUC/ID: {}", config.identificacion), 7.0, false);
            page.avanzar(3.4);
        }

        page.avanzar(1.5);
        page.linea(MARGEN, ANCHO - MARGEN, 0.4);
        page.avanzar(3.5);

        page.texto(
            MARGEN,
            &format!("Ticket: {}", venta.venta.numero_ticket),
            7.5,
            true,
        );
        page.avanzar(4.0);
        let fecha = venta.venta.fecha.get(0..19).unwrap_or(&venta.venta.fecha);
        page.texto(MARGEN, &format!("Fecha: {fecha}"), 7.5, false);
        page.avanzar(4.0);

        page.linea(MARGEN, ANCHO - MARGEN, 0.4);
        page.avanzar(3.5);

        for item in &venta.items {
            for linea in envolver(
                &item.nombre_medicamento,
                caracteres_por_linea(ancho_util, 8.0),
            ) {
                page.texto(MARGEN, &linea, 8.0, false);
                page.avanzar(3.8);
            }

            let detalle = format!(
                "{} x {}",
                item.cantidad,
                moneda(item.precio_unitario, simbolo)
            );
            page.texto(MARGEN, &detalle, 7.5, false);
            page.texto_derecha(ANCHO - MARGEN, &moneda(item.subtotal, simbolo), 7.5, false);
            page.avanzar(3.8);

            if item.descuento > 0.0 {
                page.texto(MARGEN, "Descuento", 7.0, false);
                page.texto_derecha(
                    ANCHO - MARGEN,
                    &format!("-{}", moneda(item.descuento, simbolo)),
                    7.0,
                    false,
                );
                page.avanzar(3.4);
            }

            page.avanzar(1.2);
        }

        page.linea(MARGEN, ANCHO - MARGEN, 0.4);
        page.avanzar(3.5);

        fila(
            page,
            "Subtotal",
            &moneda(venta.venta.subtotal, simbolo),
            false,
        );
        if venta.venta.impuesto > 0.0 {
            fila(
                page,
                "Impuesto",
                &moneda(venta.venta.impuesto, simbolo),
                false,
            );
        }
        if venta.venta.descuento > 0.0 {
            fila(
                page,
                "Descuento",
                &format!("-{}", moneda(venta.venta.descuento, simbolo)),
                false,
            );
        }
        fila(page, "TOTAL", &moneda(venta.venta.total, simbolo), true);

        page.avanzar(1.5);
        page.linea(MARGEN, ANCHO - MARGEN, 0.4);
        page.avanzar(3.5);

        fila(
            page,
            &format!("Pago ({})", venta.venta.metodo_pago),
            &moneda(venta.venta.monto_recibido, simbolo),
            false,
        );
        fila(page, "Cambio", &moneda(venta.venta.cambio, simbolo), false);

        if venta.venta.estado == "anulada" {
            page.avanzar(2.0);
            page.texto_centro("*** VENTA ANULADA ***", 9.0, true);
            page.avanzar(5.0);
        }

        page.avanzar(2.0);
        page.linea(MARGEN, ANCHO - MARGEN, 0.4);
        page.avanzar(4.0);

        for linea in envolver(&config.pie_ticket, caracteres_por_linea(ancho_util, 8.0)) {
            page.texto_centro(&linea, 8.0, false);
            page.avanzar(4.0);
        }
    }

    builder.finalizar()
}

fn fila(page: &mut crate::pdf::layout::PageBuilder, etiqueta: &str, valor: &str, bold: bool) {
    let size = if bold { 10.0 } else { 8.0 };
    if bold {
        page.texto(MARGEN, etiqueta, size, true);
        page.texto_derecha(ANCHO - MARGEN, valor, size, true);
    } else {
        page.texto(MARGEN, etiqueta, size, false);
        page.texto_derecha(ANCHO - MARGEN, valor, size, false);
    }
    page.avanzar(if bold { 5.0 } else { 4.0 });
}
