import { invoke } from "@tauri-apps/api/core";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { appKey, refersTo } from "../bar/apps";
import { CloseIcon } from "../bar/icons";
import { useIcon } from "../bar/useIcon";
import type { HoverContent, WindowInfo } from "../types";
import { cx } from "../ui/cx";
import { WindowShot } from "./WindowShot";
import card from "./PreviewCard.module.css";
import styles from "./HoverPreview.module.css";

/** Whether a window belongs to the dock app of this key (the same grouping as `buildApps`). */
const belongsTo = (info: WindowInfo, key: string) =>
  (appKey(info.aumid, info.exe) || `window:${info.id}`) === key ||
  info.aumid === key ||
  refersTo({ aumid: key, exe: "" }, info.exe);

const hide = () => invoke("hide_hover_preview");

/** One window of the app: its picture, icon, title, close. */
function Tile({ window: info }: { window: WindowInfo }) {
  const { t } = useTranslation();
  const icon = useIcon(info.icon_key);
  return (
    <div className={cx(card.holder, styles.holder)}>
      <button
        type="button"
        className={cx(card.card, styles.tile)}
        data-active={info.active || undefined}
        data-solid={info.minimized || undefined}
        data-attention={info.attention || undefined}
        title={info.title}
        onClick={() => {
          void invoke("activate_window", { id: info.id, toggle: false }).finally(hide);
        }}
      >
        {/* A minimised window has nothing to show: its icon stands in for the preview. */}
        <div className={cx(card.screen, styles.preview)}>
          {info.minimized ? (
            icon && <img className={styles.bigIcon} src={icon} alt="" draggable={false} />
          ) : (
            <WindowShot id={info.id} />
          )}
        </div>
        <div className={styles.footer}>
          {icon && <img className={styles.icon} src={icon} alt="" draggable={false} />}
          <span className={styles.title}>{info.title}</span>
        </div>
      </button>
      <button
        type="button"
        className={cx(card.close, styles.close)}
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
 * The preview over a dock app: a tile with a picture of each of its windows. The
 * window is shown and hidden by the backend (`hover_preview.rs`), which also closes it when
 * the mouse leaves; this page lists the windows and shows their pictures.
 */
export function HoverPreview() {
  const [key, setKey] = useState<string | null>(null);
  const [windows, setWindows] = useState<WindowInfo[]>([]);
  // The name of an app with no window, shown alone.
  const [label, setLabel] = useState<string | null>(null);
  // How many windows the opened preview was sized for: another number means it is stale.
  const sizedFor = useRef(0);
  // Counts the opens: the cards play their entrance again each time.
  const [opens, setOpens] = useState(0);
  // Changes at every open and close: a list asked before that arrives too late.
  const asked = useRef(0);
  // The key on screen: a new label for it (the volume turning) is not a new entrance.
  const shownKey = useRef<string | null>(null);

  const load = useCallback((next: string) => {
    const generation = ++asked.current;
    invoke<WindowInfo[]>("list_windows")
      .then((list) => {
        if (generation === asked.current) setWindows(list.filter((info) => belongsTo(info, next)));
      })
      .catch(() => generation === asked.current && setWindows([]));
  }, []);

  useEffect(() => {
    const opened = (content: HoverContent) => {
      sizedFor.current = 0;
      if (content.key !== shownKey.current) setOpens((count) => count + 1);
      shownKey.current = content.key;
      setKey(content.key);
      setLabel(content.name);
      if (content.name === null) load(content.key);
      else {
        asked.current += 1;
        setWindows([]);
      }
    };
    const unlisten = getCurrentWebviewWindow().listen<HoverContent>("hover-open", (event) => opened(event.payload));
    // Closed: forget the windows, or their pictures would be taken again and again unseen.
    const closed = getCurrentWebviewWindow().listen("hover-closed", () => {
      asked.current += 1;
      shownKey.current = null;
      setKey(null);
      setLabel(null);
      setWindows([]);
    });
    void invoke<HoverContent | null>("hover_request").then((initial) => initial && opened(initial));
    return () => {
      void unlisten.then((off) => off());
      void closed.then((off) => off());
    };
  }, [load]);

  // Live: a window of the app opens or closes while the preview is up.
  useEffect(() => {
    // A label is sized for a name, not for pictures.
    if (!key || label !== null) return;
    const unlisten = listen<WindowInfo[]>("windows-changed", (event) => {
      const mine = event.payload.filter((info) => belongsTo(info, key));
      if (sizedFor.current > 0 && mine.length !== sizedFor.current) {
        // The preview has the wrong size now: close it, the next hover sizes it again.
        void hide();
        return;
      }
      setWindows(mine);
    });
    return () => void unlisten.then((off) => off());
  }, [key, label]);

  useEffect(() => {
    if (windows.length > 0 && sizedFor.current === 0) sizedFor.current = windows.length;
  }, [windows]);

  if (label !== null) {
    return (
      <div key={opens} className={styles.label}>
        <span>{label}</span>
      </div>
    );
  }

  return (
    <div key={opens} className={styles.panel}>
      <div className={styles.grid}>
        {windows.map((info) => (
          <Tile key={info.id} window={info} />
        ))}
      </div>
    </div>
  );
}
