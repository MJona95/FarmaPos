import { invoke } from "@tauri-apps/api/core";
import type {
  AbrirCajaInput,
  CajaSesion,
  MovimientoCajaInput,
} from "../types/caja";
import type { CajaSesionDetalle } from "../types/reporte";

export function abrirCaja(input: AbrirCajaInput): Promise<CajaSesion> {
  return invoke<CajaSesion>("abrir_caja", { input });
}

export function obtenerCajaAbierta(): Promise<CajaSesion | null> {
  return invoke<CajaSesion | null>("obtener_caja_abierta");
}

export function registrarMovimientoCaja(
  input: MovimientoCajaInput,
): Promise<CajaSesionDetalle> {
  return invoke<CajaSesionDetalle>("registrar_movimiento_caja", { input });
}

export function cerrarCaja(
  id: number,
  montoReal: number,
): Promise<CajaSesionDetalle> {
  return invoke<CajaSesionDetalle>("cerrar_caja", { id, montoReal });
}

export function listarCajas(
  desde: string,
  hasta: string,
): Promise<CajaSesion[]> {
  return invoke<CajaSesion[]>("listar_cajas", { desde, hasta });
}

export function obtenerCaja(id: number): Promise<CajaSesionDetalle> {
  return invoke<CajaSesionDetalle>("obtener_caja", { id });
}
