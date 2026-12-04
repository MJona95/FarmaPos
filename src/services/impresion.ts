import { invoke } from "@tauri-apps/api/core";
import type { ArchivoGenerado } from "../types/reporte";

export function generarTicketPdf(ventaId: number): Promise<ArchivoGenerado> {
  return invoke<ArchivoGenerado>("generar_ticket_pdf", { ventaId });
}

export function generarReporteVentasPdf(
  desde: string,
  hasta: string,
): Promise<ArchivoGenerado> {
  return invoke<ArchivoGenerado>("generar_reporte_ventas_pdf", { desde, hasta });
}

export function generarReporteInventarioPdf(): Promise<ArchivoGenerado> {
  return invoke<ArchivoGenerado>("generar_reporte_inventario_pdf");
}

export function generarReporteVencimientosPdf(
  dias = 90,
): Promise<ArchivoGenerado> {
  return invoke<ArchivoGenerado>("generar_reporte_vencimientos_pdf", { dias });
}

export function generarReporteCajaPdf(
  desde: string,
  hasta: string,
): Promise<ArchivoGenerado> {
  return invoke<ArchivoGenerado>("generar_reporte_caja_pdf", { desde, hasta });
}
