import { invoke } from "@tauri-apps/api/core";
import type { SyncQueueItem, SyncStatus } from "../types/sync";

export function getSyncStatus(): Promise<SyncStatus> {
  return invoke<SyncStatus>("get_sync_status");
}

export function listarCola(status?: string): Promise<SyncQueueItem[]> {
  return invoke<SyncQueueItem[]>("listar_cola", { status: status ?? null });
}

export function retryFailed(): Promise<number> {
  return invoke<number>("retry_failed");
}

export function syncNow(): Promise<SyncStatus> {
  return invoke<SyncStatus>("sync_now");
}
