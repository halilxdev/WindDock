import { invoke } from "@tauri-apps/api/core";
import { useEffect } from "react";
import type { BarContext, StaleWallpaper } from "../types";
import { currentMoment } from "./moment";
import { applyWallpaper } from "./render";

/** Time for Windows to settle after a display change, before drawing again (ms). */
const SETTLE_MS = 2000;
/** How often a wallpaper that follows the time of day is looked at (ms). */
const LOOK_MS = 60_000;

/** The dock of a monitor draws WindDock's wallpaper there again once its resolution or
 *  orientation has changed (the backend renews the context at every display change), or, for a
 *  wallpaper that follows the time of day, once the quarter hour has passed. The first dock
 *  also does it for the screens that have none. */
export function useWallpaperRefresh(context: BarContext | null) {
  useEffect(() => {
    if (!context) return;
    const id = context.monitor_id;
    let busy = false;
    const refresh = async () => {
      if (busy) return;
      busy = true;
      try {
        const stale = await invoke<StaleWallpaper[]>("stale_wallpapers", {
          monitorId: id,
          moment: currentMoment(),
        });
        for (const { source, ...monitor } of stale) await applyWallpaper(source, monitor);
      } catch (err) {
        // The old picture stays, which Windows crops to the screen.
        console.error(err);
      } finally {
        busy = false;
      }
    };
    const soon = window.setTimeout(() => void refresh(), SETTLE_MS);
    const often = window.setInterval(() => void refresh(), LOOK_MS);
    return () => {
      window.clearTimeout(soon);
      window.clearInterval(often);
    };
  }, [context]);
}
