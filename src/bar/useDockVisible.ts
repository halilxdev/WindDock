import { useEffect, useState } from "react";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";

/**
 * Whether the dock is shown. Always, except for a hidden dock ("auto hide"): the backend then
 * tells the page when the mouse reaches the bottom edge (`dock-visible`), so that the page plays
 * its enter and exit animation before the window is really shown or hidden.
 */
export function useDockVisible(autoHide: boolean | undefined): boolean {
  const [visible, setVisible] = useState(true);

  // The setting itself changed (or arrived): a hidden dock starts hidden, a normal one is shown.
  useEffect(() => {
    if (autoHide !== undefined) setVisible(!autoHide);
  }, [autoHide]);

  useEffect(() => {
    const unlisten = getCurrentWebviewWindow().listen<boolean>("dock-visible", (event) =>
      setVisible(event.payload),
    );
    return () => {
      void unlisten.then((off) => off());
    };
  }, []);

  return visible;
}
