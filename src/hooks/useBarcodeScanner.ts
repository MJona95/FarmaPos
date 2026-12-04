import { useEffect, useRef } from "react";

interface Options {
  onScan: (codigo: string) => void;
  minLength?: number;
  enabled?: boolean;
}

/**
 * Escucha la entrada rápida de un lector de código de barras (ráfaga de
 * caracteres terminada en Enter). Ignora los campos de texto para no interferir
 * con la escritura normal.
 */
export function useBarcodeScanner({
  onScan,
  minLength = 4,
  enabled = true,
}: Options) {
  const buffer = useRef("");
  const lastKey = useRef(0);

  useEffect(() => {
    if (!enabled) {
      return;
    }

    const handleKeyDown = (event: KeyboardEvent) => {
      const target = event.target as HTMLElement | null;
      const tag = target?.tagName;
      if (tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT") {
        return;
      }

      const now = Date.now();
      if (now - lastKey.current > 120) {
        buffer.current = "";
      }
      lastKey.current = now;

      if (event.key === "Enter") {
        if (buffer.current.length >= minLength) {
          onScan(buffer.current);
        }
        buffer.current = "";
        return;
      }

      if (event.key.length === 1) {
        buffer.current += event.key;
      }
    };

    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [enabled, minLength, onScan]);
}
