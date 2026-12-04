import { useCallback, useEffect, useState } from "react";
import { getSyncStatus } from "../services/sync";
import type { SyncStatus } from "../types/sync";

export function useSyncStatus(intervalMs = 15_000) {
  const [status, setStatus] = useState<SyncStatus | null>(null);

  const refresh = useCallback(async () => {
    try {
      setStatus(await getSyncStatus());
    } catch {
      setStatus(null);
    }
  }, []);

  useEffect(() => {
    void refresh();
    const timer = window.setInterval(() => {
      void refresh();
    }, intervalMs);
    return () => window.clearInterval(timer);
  }, [intervalMs, refresh]);

  return { status, refresh };
}
