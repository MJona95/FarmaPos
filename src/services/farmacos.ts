import { invoke } from "@tauri-apps/api/core";
import type { Farmaco, FarmacoInput } from "../types/farmaco";

export function listarFarmacos(
  busqueda?: string,
  soloActivos = true,
): Promise<Farmaco[]> {
  return invoke<Farmaco[]>("listar_farmacos", {
    busqueda: busqueda ?? null,
    soloActivos,
  });
}

export function crearFarmaco(input: FarmacoInput): Promise<Farmaco> {
  return invoke<Farmaco>("crear_farmaco", { input });
}

export function actualizarFarmaco(
  id: number,
  input: FarmacoInput,
): Promise<Farmaco> {
  return invoke<Farmaco>("actualizar_farmaco", { id, input });
}
