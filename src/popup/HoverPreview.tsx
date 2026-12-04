import { invoke } from "@tauri-apps/api/core";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { appKey } from "../bar/apps";
import { CloseIcon } from "../bar/icons";
import { useIcon } from "../bar/useIcon";
import type { HoverContent, PreviewSlot, WindowInfo } from "../types";
import { cx } from "../ui/cx";
import { previewZoom } from "./previewZoom";
import card from "./PreviewCard.module.css";
import styles from "./HoverPreview.module.css";

const LABEL = getCurrentWebviewWindow().label;

/** The window's key among the dock apps (the same as `buildApps`). */
const windowKey = (info: WindowInfo) => appKey(info.aumid, info.exe) || `window:${info.id}`;

const hide = () => invoke("hide_hover_preview");

/** One window of the app: its live preview (drawn by Windows in the box), icon, title, close. */
function Tile({
  window: info,
  box,
}: {
  window: WindowInfo;
  box: (node: HTMLDivElement | null) => void;
}) {
  const { t } = useTranslation();
  const icon = useIcon(info.icon_key);
  return (
    <div className={styles.holder}>
      <button
        type="button"
        className={cx(card.card, styles.tile)}
        data-active={info.active || undefined}
        data-solid={info.minimized || undefined}
        title={info.title}
        onClick={() => {
          void invoke("activate_window", { id: info.id, toggle: false }).finally(hide);
        }}
      >
        {/* A minimised window has nothing to show: its icon stands in for the preview. */}
        <div ref={info.minimized ? undefined : box} className={cx(card.screen, styles.preview)}>
          {info.minimized && icon && <img className={styles.bigIcon} src={icon} alt="" draggable={false} />}
        </div>
        <div className={styles.footer}>
          {icon && <img className={styles.icon} src={icon} alt="" draggable={false} />}
          <span className={styles.title}>{info.title}</span>
        </div>
      </button>
      <button
        type="button"
        className={styles.close}
        title={t("menu.close")}
        aria-label={t("menu.close")}
        onClick={() => void invoke("close_window", { id: info.id })}
      >
        <CloseIcon />
      </button>
    </div>
  );
}

/**
 * The preview over a dock app: a tile with a live thumbnail for each of its windows. The
 * window is shown and hidden by the backend (`hover_preview.rs`), which also closes it when
 * the mouse leaves; this page lists the windows and reserves the boxes for the thumbnails.
 */
export function HoverPreview() {
  const [key, setKey] = useState<string | null>(null);
  const [windows, setWindows] = useState<WindowInfo[]>([]);
  const boxes = useRef(new Map<number, HTMLDivElement>());
  const grid = useRef<HTMLDivElement>(null);
  // How many windows the opened preview was sized for: another number means it is stale.
  const sizedFor = useRef(0);

  const load = useCallback((next: string) => {
    invoke<WindowInfo[]>("list_windows")
      .then((list) => setWindows(list.filter((info) => windowKey(info) === next)))
      .catch(() => setWindows([]));
  }, []);

  useEffect(() => {
    const opened = (content: HoverContent) => {
      sizedFor.current = 0;
      setKey(content.key);
      load(content.key);
    };
    const unlisten = getCurrentWebviewWindow().listen<HoverContent>("hover-open", (event) => opened(event.payload));
    void invoke<HoverContent | null>("hover_request").then((initial) => initial && opened(initial));
    return () => void unlisten.then((off) => off());
  }, [load]);

  // Live: a window of the app opens or closes while the preview is up.
  useEffect(() => {
    if (!key) return;
    const unlisten = listen<WindowInfo[]>("windows-changed", (event) => {
      const mine = event.payload.filter((info) => windowKey(info) === key);
      if (sizedFor.current > 0 && mine.length !== sizedFor.current) {
        // The preview has the wrong size now: close it, the next hover sizes it again.
        void hide();
        return;
      }
      setWindows(mine);
    });
    return () => void unlisten.then((off) => off());
  }, [key]);

  useEffect(() => {
    if (windows.length > 0 && sizedFor.current === 0) sizedFor.current = windows.length;
  }, [windows]);

  // Tell Windows where to draw each thumbnail; again whenever the layout moves.
  const syncPreviews = useCallback(() => {
    const slots: PreviewSlot[] = [];
    for (const [id, node] of boxes.current) {
      const rect = node.getBoundingClientRect();
      if (rect.width > 0 && rect.height > 0) {
        slots.push({ id, x: rect.left, y: rect.top, width: rect.width, height: rect.height, zoom: previewZoom(node) });
      }
    }
    void invoke("set_previews", { slots, target: LABEL });
  }, []);

  useLayoutEffect(() => {
    syncPreviews();
    const node = grid.current;
    const observer = new ResizeObserver(syncPreviews);
    if (node) observer.observe(node);
    return () => observer.disconnect();
  }, [syncPreviews, windows]);

  const box = (id: number) => (node: HTMLDivElement | null) => {
    if (node) boxes.current.set(id, node);
    else boxes.current.delete(id);
  };

  return (
    <div className={styles.panel}>
      <div ref={grid} className={styles.grid}>
        {windows.map((info) => (
          <Tile key={info.id} window={info} box={box(info.id)} />
        ))}
      </div>
    </div>
  );
}
