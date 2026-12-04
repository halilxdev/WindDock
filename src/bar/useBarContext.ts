import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import type { BarContext } from "../types";

/** Context of the bar this window shows: asked once, then kept in sync by events. */
export function useBarContext(): BarContext | null {
  const [context, setContext] = useState<BarContext | null>(null);

  useEffect(() => {
    let cancelled = false;
    const unlisten = getCurrentWebviewWindow().listen<BarContext>("bar-context", (event) =>
      setContext(event.payload),
    );
    invoke<BarContext | null>("bar_context").then((initial) => {
      if (!cancelled && initial) setContext((current) => current ?? initial);
    });
    return () => {
      cancelled = true;
      unlisten.then((off) => off());
    };
  }, []);

  return context;
}
