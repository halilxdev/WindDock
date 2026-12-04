import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { WindowInfo } from "../types";

/** Every open window, kept in sync with the backend (each bar filters its own monitor). */
export function useWindows(): WindowInfo[] {
  const [windows, setWindows] = useState<WindowInfo[]>([]);

  useEffect(() => {
    let cancelled = false;
    const unlisten = listen<WindowInfo[]>("windows-changed", (event) => setWindows(event.payload));
    invoke<WindowInfo[]>("list_windows").then((initial) => {
      if (!cancelled) setWindows(initial);
    });
    return () => {
      cancelled = true;
      unlisten.then((off) => off());
    };
  }, []);

  return windows;
}
