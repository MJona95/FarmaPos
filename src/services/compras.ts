import { invoke } from "@tauri-apps/api/core";
import type { Compra, CompraDetalle, CompraInput } from "../types/compra";

export function registrarCompra(input: CompraInput): Promise<CompraDetalle> {
  return invoke<CompraDetalle>("registrar_compra", { input });
}

export function listarCompras(limite = 50): Promise<Compra[]> {
  return invoke<Compra[]>("listar_compras", { limite });
}

export function obtenerCompra(id: number): Promise<CompraDetalle> {
  return invoke<CompraDetalle>("obtener_compra", { id });
}
