import { invoke } from "@tauri-apps/api/core";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { useEffect, useState } from "react";
import type { AppMenuPayload, OverflowPayload } from "../bar/apps";
import type { PopupContent } from "../types";
import { AppMenu } from "./AppMenu";
import { OverflowList } from "./OverflowList";
import { BluetoothPanel } from "./BluetoothPanel";
import { NetworkPanel } from "./NetworkPanel";
import { VolumePanel } from "./VolumePanel";
import styles from "./Popup.module.css";

/** Content of the shared popup window: asked once, then kept in sync by events. */
function usePopupContent(): PopupContent | null {
  const [content, setContent] = useState<PopupContent | null>(null);

  useEffect(() => {
    let cancelled = false;
    const unlisten = getCurrentWebviewWindow().listen<PopupContent>("popup-open", (event) =>
      setContent(event.payload),
    );
    invoke<PopupContent | null>("popup_request").then((initial) => {
      if (!cancelled && initial) setContent((current) => current ?? initial);
    });
    return () => {
      cancelled = true;
      unlisten.then((off) => off());
    };
  }, []);

  return content;
}

/** The popup window: a glass panel whose content depends on what was requested. */
export function Popup() {
  const content = usePopupContent();

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") void invoke("hide_popup");
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  return (
    <div className={styles.popup} onContextMenu={(event) => event.preventDefault()}>
      {content?.kind === "app-menu" && <AppMenu payload={content.payload as AppMenuPayload} />}
      {content?.kind === "volume" && <VolumePanel />}
      {content?.kind === "bluetooth" && <BluetoothPanel />}
      {content?.kind === "network" && <NetworkPanel />}
      {content?.kind === "apps-overflow" && (
        <OverflowList payload={content.payload as OverflowPayload} />
      )}
    </div>
  );
}
