import { invoke } from "@tauri-apps/api/core";
import type { Venta, VentaDetalle, VentaInput } from "../types/venta";

export function registrarVenta(input: VentaInput): Promise<VentaDetalle> {
  return invoke<VentaDetalle>("registrar_venta", { input });
}

export function listarVentas(limite = 50): Promise<Venta[]> {
  return invoke<Venta[]>("listar_ventas", { limite });
}

export function obtenerVenta(id: number): Promise<VentaDetalle> {
  return invoke<VentaDetalle>("obtener_venta", { id });
}

export function anularVenta(id: number): Promise<Venta> {
  return invoke<Venta>("anular_venta", { id });
}
