import { invoke } from "@tauri-apps/api/core";
import type { ConfigEmpresa } from "../types/config";

export function getConfig(): Promise<ConfigEmpresa> {
  return invoke<ConfigEmpresa>("get_config");
}

export function setConfig(config: ConfigEmpresa): Promise<ConfigEmpresa> {
  return invoke<ConfigEmpresa>("set_config", { config });
}
