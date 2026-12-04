import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";

/**
 * Sliding the dock by one of its separators. The backend moves the window itself (it follows
 * the mouse on its own thread, then eases the dock to where it was dropped), and tells the page
 * when the drag is over, so the page can show the "grabbing" cursor meanwhile.
 */
export function useDockDrag() {
  const [dragging, setDragging] = useState(false);

  useEffect(() => {
    const unlisten = getCurrentWebviewWindow().listen("dock-drag-end", () => setDragging(false));
    return () => {
      void unlisten.then((off) => off());
    };
  }, []);

  const start = useCallback(() => {
    setDragging(true);
    invoke("start_dock_drag").catch(() => setDragging(false));
  }, []);

  return { dragging, start };
}
