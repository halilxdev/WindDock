import { invoke } from "@tauri-apps/api/core";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { useEffect, useRef, useState } from "react";
import type { AppMenuPayload, OverflowPayload } from "../bar/apps";
import type { Place, PopupContent, StartPayload } from "../types";
import { useAdaptiveLook } from "../ui/useAdaptiveLook";
import { AppMenu } from "./AppMenu";
import { OverflowList } from "./OverflowList";
import { SearchMenu } from "./SearchMenu";
import { StartScreen } from "./StartScreen";
import { BluetoothPanel } from "./BluetoothPanel";
import { CalendarPanel } from "./CalendarPanel";
import { ConfigIssuesPanel } from "./ConfigIssuesPanel";
import { DockMenu } from "./DockMenu";
import { ForecastPanel } from "./ForecastPanel";
import { NetworkPanel } from "./NetworkPanel";
import { UpdatePanel } from "./UpdatePanel";
import { VolumePanel } from "./VolumePanel";
import styles from "./Popup.module.css";

/**
 * Content of the shared popup window: asked once, then kept in sync by events. Cleared when the
 * window closes: a panel left mounted would go on polling (and photographing windows) unseen.
 */
function usePopupContent(): { content: PopupContent | null; opened: number } {
  const [content, setContent] = useState<PopupContent | null>(null);
  // Counts the opens: a panel is remounted (search text, scroll...) at each of them.
  const [opened, setOpened] = useState(0);

  useEffect(() => {
    let cancelled = false;
    const unlisten = getCurrentWebviewWindow().listen<PopupContent>("popup-open", (event) =>
      {
        setContent(event.payload);
        setOpened((count) => count + 1);
      },
    );
    const closed = getCurrentWebviewWindow().listen("popup-closed", () => setContent(null));
    invoke<PopupContent | null>("popup_request").then((initial) => {
      if (!cancelled && initial) setContent((current) => current ?? initial);
    });
    return () => {
      cancelled = true;
      unlisten.then((off) => off());
      closed.then((off) => off());
    };
  }, []);

  return { content, opened };
}

/** The popup window: a glass panel whose content depends on what was requested. */
export function Popup() {
  const { content, opened } = usePopupContent();
  const panel = useRef<HTMLDivElement>(null);
  // The colours of an adaptive theme (Chameleon, Horizon), as on the dock.
  useAdaptiveLook(panel, opened);

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") void invoke("hide_popup");
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  if (!content) return null;

  const fullScreen = content.kind === "start";

  return (
    <>
      {!fullScreen && (
        <div
          className={styles.outside}
          onPointerDown={() => void invoke("hide_popup")}
          onContextMenu={(event) => event.preventDefault()}
        />
      )}
      <div
        key={opened}
        ref={panel}
        className={styles.popup}
        data-full-screen={fullScreen || undefined}
        data-fill={content.kind === "search" || undefined}
        onContextMenu={(event) => event.preventDefault()}
      >
        {content.kind === "app-menu" && <AppMenu payload={content.payload as AppMenuPayload} />}
        {content.kind === "start" && <StartScreen payload={content.payload as StartPayload | null} />}
        {content.kind === "search" && (
          <SearchMenu initialQuery={(content.payload as { query?: string } | null)?.query ?? ""} />
        )}
        {content.kind === "volume" && <VolumePanel />}
        {content.kind === "bluetooth" && <BluetoothPanel />}
        {content.kind === "network" && <NetworkPanel />}
        {content.kind === "config-issues" && <ConfigIssuesPanel />}
        {content.kind === "update" && <UpdatePanel />}
        {content.kind === "calendar" && <CalendarPanel />}
        {content.kind === "dock-menu" && <DockMenu />}
        {content.kind === "forecast" && <ForecastPanel place={(content.payload as { place: Place }).place} />}
        {content.kind === "apps-overflow" && (
          <OverflowList payload={content.payload as OverflowPayload} />
        )}
      </div>
    </>
  );
}
