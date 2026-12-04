import { invoke } from "@tauri-apps/api/core";
import type { Lote, LoteDetalle } from "../types/lote";
import type { Medicamento, MedicamentoInput } from "../types/medicamento";

export function listarMedicamentos(
  busqueda?: string,
  soloActivos = true,
): Promise<Medicamento[]> {
  return invoke<Medicamento[]>("listar_medicamentos", {
    busqueda: busqueda ?? null,
    soloActivos,
  });
}

export function obtenerMedicamento(id: number): Promise<Medicamento> {
  return invoke<Medicamento>("obtener_medicamento", { id });
}

export function buscarPorCodigo(codigo: string): Promise<Medicamento | null> {
  return invoke<Medicamento | null>("buscar_por_codigo", { codigo });
}

export function crearMedicamento(input: MedicamentoInput): Promise<Medicamento> {
  return invoke<Medicamento>("crear_medicamento", { input });
}

export function actualizarMedicamento(
  id: number,
  input: MedicamentoInput,
): Promise<Medicamento> {
  return invoke<Medicamento>("actualizar_medicamento", { id, input });
}

export function listarLotes(medicamentoId: number): Promise<Lote[]> {
  return invoke<Lote[]>("listar_lotes", { medicamentoId });
}

export function lotesPorVencer(dias = 30): Promise<LoteDetalle[]> {
  return invoke<LoteDetalle[]>("lotes_por_vencer", { dias });
}

export function stockBajo(): Promise<Medicamento[]> {
  return invoke<Medicamento[]>("stock_bajo");
}
