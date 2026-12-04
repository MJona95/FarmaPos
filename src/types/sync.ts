export interface SyncStatus {
  pending: number;
  sent: number;
  error: number;
  lastSync: string | null;
}

export interface SyncQueueItem {
  id: number;
  entityType: string;
  entityId: number;
  operation: string;
  payload: string | null;
  status: string;
  attempts: number;
  lastError: string | null;
  createdAt: string;
  updatedAt: string;
  syncedAt: string | null;
}
