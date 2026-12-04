//! Generación de PDFs (ticket térmico y reportes A4) en Rust.

pub mod layout;
pub mod reporte_caja;
pub mod reporte_inventario;
pub mod reporte_vencimientos;
pub mod reporte_ventas;
pub mod ticket;

pub use reporte_caja::render as render_reporte_caja;
pub use reporte_inventario::render as render_reporte_inventario;
pub use reporte_vencimientos::render as render_reporte_vencimientos;
pub use reporte_ventas::render as render_reporte_ventas;
pub use ticket::render_ticket;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::*;

    fn config() -> ConfigEmpresa {
        ConfigEmpresa::default()
    }

    fn venta_detalle() -> VentaDetalle {
        VentaDetalle {
            venta: Venta {
                id: 1,
                numero_ticket: "T20261204-ABC123".into(),
                fecha: "2026-12-04 10:00:00".into(),
                subtotal: 10.0,
                impuesto: 0.0,
                descuento: 0.0,
                total: 10.0,
                metodo_pago: "efectivo".into(),
                monto_recibido: 20.0,
                cambio: 10.0,
                estado: "completada".into(),
                created_at: "2026-12-04 10:00:00".into(),
            },
            items: vec![VentaItem {
                id: 1,
                venta_id: 1,
                medicamento_id: 1,
                lote_id: Some(1),
                nombre_medicamento: "Paracetamol 500mg".into(),
                cantidad: 2,
                precio_unitario: 5.0,
                descuento: 0.0,
                subtotal: 10.0,
            }],
        }
    }

    #[test]
    fn genera_ticket_pdf_valido() {
        let bytes = render_ticket(&venta_detalle(), &config());
        assert!(bytes.starts_with(b"%PDF-"), "el ticket no es un PDF válido");
    }

    #[test]
    fn genera_reporte_ventas_valido() {
        let reporte = ReporteVentas {
            desde: "2026-12-01".into(),
            hasta: "2026-12-04".into(),
            total_ventas: 10.0,
            subtotal: 10.0,
            impuesto: 0.0,
            descuento: 0.0,
            cantidad_tickets: 1,
            ticket_promedio: 10.0,
            cantidad_anuladas: 0,
            total_anuladas: 0.0,
            por_metodo_pago: vec![ResumenMetodoPago {
                metodo_pago: "efectivo".into(),
                cantidad: 1,
                total: 10.0,
            }],
            top_productos: vec![ProductoVendido {
                medicamento_id: 1,
                nombre: "Paracetamol 500mg".into(),
                cantidad: 2,
                total: 10.0,
            }],
        };
        let bytes = render_reporte_ventas(&reporte, &config());
        assert!(bytes.starts_with(b"%PDF-"));
    }

    #[test]
    fn genera_reportes_vacios_validos() {
        let inventario = ReporteInventario {
            items: vec![],
            resumen: ResumenInventario {
                total_items: 0,
                total_unidades: 0,
                valor_costo: 0.0,
                valor_venta: 0.0,
                items_bajo_minimo: 0,
            },
        };
        assert!(render_reporte_inventario(&inventario, &config()).starts_with(b"%PDF-"));

        let vencimientos = ReporteVencimientos {
            dias: 90,
            items: vec![],
            resumen: ResumenVencimientos {
                total_lotes: 0,
                lotes_vencidos: 0,
                lotes_por_vencer: 0,
                unidades_en_riesgo: 0,
                valor_en_riesgo: 0.0,
            },
        };
        assert!(render_reporte_vencimientos(&vencimientos, &config()).starts_with(b"%PDF-"));

        let caja = ReporteCaja {
            desde: "2026-12-01".into(),
            hasta: "2026-12-04".into(),
            sesiones: vec![],
            total_ventas_efectivo: 0.0,
            total_ingresos: 0.0,
            total_egresos: 0.0,
            total_diferencia: 0.0,
        };
        assert!(render_reporte_caja(&caja, &config()).starts_with(b"%PDF-"));
    }
}
