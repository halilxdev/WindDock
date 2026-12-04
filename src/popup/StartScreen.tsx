import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";
import type { MouseEvent } from "react";
import { useTranslation } from "react-i18next";
import { LockIcon, PowerIcon, RestartIcon, SettingsIcon, SignOutIcon, SleepIcon } from "../bar/icons";
import { useIcon } from "../bar/useIcon";
import type { PreviewSlot, WindowInfo } from "../types";
import { SearchMenu } from "./SearchMenu";
import styles from "./StartScreen.module.css";

type PowerAction = "lock" | "sleep" | "signout" | "restart" | "shutdown";

const POWER: { action: PowerAction; Icon: typeof LockIcon; confirm: boolean }[] = [
  { action: "lock", Icon: LockIcon, confirm: false },
  { action: "sleep", Icon: SleepIcon, confirm: false },
  { action: "signout", Icon: SignOutIcon, confirm: true },
  { action: "restart", Icon: RestartIcon, confirm: true },
  { action: "shutdown", Icon: PowerIcon, confirm: true },
];

const close = () => invoke("hide_popup");

/** One open window: its live preview (drawn by Windows in the reserved box), icon and title. */
function WindowTile({ window: info, box }: { window: WindowInfo; box: (node: HTMLDivElement | null) => void }) {
  const icon = useIcon(info.icon_key);
  return (
    <button
      type="button"
      className={styles.tile}
      data-active={info.active || undefined}
      title={info.title}
      onClick={() => {
        void invoke("activate_window", { id: info.id }).finally(close);
      }}
    >
      {/* A minimised window has nothing to show: its icon stands in for the preview. */}
      <div ref={info.minimized ? undefined : box} className={styles.preview}>
        {info.minimized && icon && <img className={styles.bigIcon} src={icon} alt="" draggable={false} />}
      </div>
      <div className={styles.tileFooter}>
        {icon && <img className={styles.icon} src={icon} alt="" draggable={false} />}
        <span className={styles.tileTitle}>{info.title}</span>
      </div>
    </button>
  );
}

/**
 * The Start screen: full screen over one monitor, the blurred desktop behind. Search at the
 * top (typing filters the apps), the open windows with live previews in the middle, WinDock
 * and power actions at the bottom. A click on the empty background closes it.
 */
export function StartScreen() {
  const { t } = useTranslation();
  const [windows, setWindows] = useState<WindowInfo[]>([]);
  const [searching, setSearching] = useState(false);
  // The destructive action waiting for a second click.
  const [pending, setPending] = useState<PowerAction | null>(null);
  const boxes = useRef(new Map<number, HTMLDivElement>());
  const grid = useRef<HTMLDivElement>(null);

  useEffect(() => {
    invoke<WindowInfo[]>("list_windows").then(setWindows).catch(() => setWindows([]));
    return () => void invoke("clear_previews");
  }, []);

  const onQueryChange = useCallback((query: string) => setSearching(query.trim() !== ""), []);

  // Tell Windows where to draw each preview; again whenever the layout moves.
  const syncPreviews = useCallback(() => {
    const slots: PreviewSlot[] = [];
    if (!searching) {
      for (const [id, node] of boxes.current) {
        const rect = node.getBoundingClientRect();
        if (rect.width > 0 && rect.height > 0) {
          slots.push({ id, x: rect.left, y: rect.top, width: rect.width, height: rect.height });
        }
      }
    }
    void invoke("set_previews", { slots });
  }, [searching]);

  useLayoutEffect(() => {
    syncPreviews();
    const node = grid.current;
    const observer = new ResizeObserver(syncPreviews);
    if (node) observer.observe(node);
    window.addEventListener("resize", syncPreviews);
    return () => {
      observer.disconnect();
      window.removeEventListener("resize", syncPreviews);
    };
  }, [syncPreviews, windows]);

  const box = (id: number) => (node: HTMLDivElement | null) => {
    if (node) boxes.current.set(id, node);
    else boxes.current.delete(id);
  };

  const power = (action: PowerAction, needsConfirm: boolean) => {
    if (needsConfirm && pending !== action) {
      setPending(action);
      return;
    }
    void invoke("power_action", { action });
    void close();
  };

  /** Closes on a click that lands on the background itself, not on something in it. */
  const dismiss = (event: MouseEvent<HTMLElement>) => {
    if (event.target === event.currentTarget) void close();
  };

  return (
    <div className={styles.screen} onClick={dismiss}>
      <div className={styles.search}>
        <SearchMenu initialQuery="" embedded onQueryChange={onQueryChange} />
      </div>

      <section className={styles.windows} onClick={dismiss} hidden={searching}>
        <h2 className={styles.sectionTitle}>{t("start.openWindows")}</h2>
        {windows.length === 0 && <p className={styles.empty}>{t("start.noWindows")}</p>}
        <div ref={grid} className={styles.grid} onClick={dismiss}>
          {windows.map((info) => (
            <WindowTile key={info.id} window={info} box={box(info.id)} />
          ))}
        </div>
      </section>

      <footer className={styles.actions} onClick={dismiss}>
        <button
          type="button"
          className={styles.action}
          title={t("start.options")}
          aria-label={t("start.options")}
          onClick={() => {
            void invoke("open_settings");
            void close();
          }}
        >
          <SettingsIcon />
        </button>
        <button
          type="button"
          className={styles.textAction}
          onClick={() => {
            void invoke("open_target", { target: "ms-settings:" });
            void close();
          }}
        >
          {t("start.windowsSettings")}
        </button>
        <button type="button" className={styles.textAction} onClick={() => invoke("quit_app")}>
          {t("start.quit")}
        </button>
        <span className={styles.divider} />
        {pending && (
          <span className={styles.confirm}>
            {t("start.confirm")} : {t(`start.${pending}`)}
          </span>
        )}
        {POWER.map(({ action, Icon, confirm }) => (
          <button
            key={action}
            type="button"
            className={styles.action}
            data-armed={pending === action || undefined}
            aria-label={t(`start.${action}`)}
            title={t(`start.${action}`)}
            onClick={() => power(action, confirm)}
          >
            <Icon />
          </button>
        ))}
      </footer>
    </div>
  );
}
