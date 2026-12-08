import { invoke } from "@tauri-apps/api/core";
import { useEffect } from "react";
import type { BarContext, StaleWallpaper } from "../types";
import { applyWallpaper } from "./render";

/** Time for Windows to settle after a display change, before drawing again (ms). */
const SETTLE_MS = 2000;

/** The dock of a monitor draws WindDock's wallpaper there again once its resolution or
 *  orientation has changed: the backend renews the context at every display change. */
export function useWallpaperRefresh(context: BarContext | null) {
  useEffect(() => {
    if (!context) return;
    const id = context.monitor_id;
    const timer = window.setTimeout(async () => {
      try {
        const stale = await invoke<StaleWallpaper | null>("stale_wallpaper", { monitorId: id });
        if (stale) await applyWallpaper(stale.source, { id, width: stale.width, height: stale.height });
      } catch (err) {
        // The old picture stays, which Windows crops to the screen.
        console.error(err);
      }
    }, SETTLE_MS);
    return () => window.clearTimeout(timer);
  }, [context]);
}
