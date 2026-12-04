import { useCallback, useEffect, useState } from "react";

/** Calls `load` now and then every `ms`, and returns the latest result and a manual refresh. */
export function usePolled<T>(load: () => Promise<T>, ms: number): [T | null, () => Promise<void>] {
  const [value, setValue] = useState<T | null>(null);

  const refresh = useCallback(async () => {
    try {
      setValue(await load());
    } catch {
      /* keep the last value */
    }
  }, [load]);

  useEffect(() => {
    void refresh();
    const timer = setInterval(refresh, ms);
    return () => clearInterval(timer);
  }, [refresh, ms]);

  return [value, refresh];
}
