import { useEffect } from "react";

export type HotkeyMap = Record<string, (event: KeyboardEvent) => void>;

export function useHotkeys(map: HotkeyMap, enabled = true) {
  useEffect(() => {
    if (!enabled) {
      return;
    }

    const handler = (event: KeyboardEvent) => {
      const action = map[event.key];
      if (action) {
        action(event);
      }
    };

    window.addEventListener("keydown", handler);
    return () => window.removeEventListener("keydown", handler);
  }, [map, enabled]);
}
