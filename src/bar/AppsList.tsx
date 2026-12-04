import { invoke } from "@tauri-apps/api/core";
import { useEffect, useLayoutEffect, useMemo, useRef, useState, type PointerEvent } from "react";
import { useTranslation } from "react-i18next";
import { BarButton } from "./BarButton";
import { MoreIcon } from "./icons";
import { buildApps, clickApp, openPopup, type AppEntry, type AppMenuPayload } from "./apps";
import { useHoverPreview } from "./useHoverPreview";
import { useIcon } from "./useIcon";
import type { BarContext, WindowInfo } from "../types";
import styles from "./AppsList.module.css";

/** Pointer movement (px) before a press becomes a drag. */
const DRAG_THRESHOLD = 6;

interface DragState {
  key: string;
  startX: number;
  startIndex: number;
  /** Width of one slot (button + gap). */
  slot: number;
  moved: boolean;
}

function AppButton({
  entry,
  offset,
  dragging,
  onPointerDown,
  onPointerMove,
  onPointerUp,
  onClick,
  onContextMenu,
}: {
  entry: AppEntry;
  offset: number;
  dragging: boolean;
  onPointerDown: (event: PointerEvent<HTMLButtonElement>) => void;
  onPointerMove: (event: PointerEvent<HTMLButtonElement>) => void;
  onPointerUp: (event: PointerEvent<HTMLButtonElement>) => void;
  onClick: () => void;
  onContextMenu: (event: React.MouseEvent<HTMLButtonElement>) => void;
}) {
  const icon = useIcon(entry.iconKey);
  const hover = useHoverPreview(entry.key, entry.windows.length, !dragging);
  const active = entry.windows.some((window) => window.active);
  const minimized = entry.windows.length > 0 && entry.windows.every((window) => window.minimized);

  return (
    <button
      type="button"
      className={styles.app}
      data-active={active}
      data-running={entry.windows.length > 0}
      data-minimized={minimized}
      data-dragging={dragging || undefined}
      style={offset ? { transform: `translateX(${offset}px)` } : undefined}
      data-key={entry.key}
      // A running app shows its preview instead of a tooltip, which would cover it.
      title={entry.windows.length === 0 ? entry.name : undefined}
      aria-label={entry.name}
      onPointerEnter={hover.onPointerEnter}
      onPointerLeave={hover.onPointerLeave}
      onPointerDown={(event) => {
        // A press is a click or a drag: the preview gets out of the way.
        hover.onPointerLeave();
        void invoke("hide_hover_preview");
        onPointerDown(event);
      }}
      onPointerMove={onPointerMove}
      onPointerUp={onPointerUp}
      onClick={onClick}
      onContextMenu={onContextMenu}
    >
      {icon && <img className={styles.icon} src={icon} alt="" draggable={false} />}
    </button>
  );
}

/** Duration (ms) and easing of the slide of an app that makes room, or takes a place. */
const SLIDE_MS = 260;
const SLIDE_EASING = "cubic-bezier(0.2, 0.9, 0.25, 1.05)";

/**
 * Animates the buttons of `list` whenever their place changes (an app is dragged over them, a
 * window opens or closes): each one starts from where it was and glides to where it is now
 * (the "FLIP" technique). `skip` is the button the pointer is holding: it follows the pointer.
 */
function useSlide(list: React.RefObject<HTMLDivElement | null>, skip: string | undefined) {
  const before = useRef<Map<string, number> | null>(null);

  // Runs after every render: positions are cheap to read.
  useLayoutEffect(() => {
    const container = list.current;
    if (!container) return;
    const now = new Map<string, number>();
    const buttons = container.querySelectorAll<HTMLElement>("[data-key]");
    const reduce = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    buttons.forEach((button) => {
      const key = button.dataset.key as string;
      // `offsetLeft` ignores transforms, so a running animation does not disturb it.
      const left = button.offsetLeft;
      now.set(key, left);
      if (reduce || key === skip || !before.current) return;
      const old = before.current.get(key);
      if (old === undefined) {
        // A new app: it grows in.
        button.animate(
          [{ opacity: 0, transform: "scale(0.6)" }, { opacity: 1, transform: "scale(1)" }],
          { duration: SLIDE_MS, easing: SLIDE_EASING },
        );
      } else if (Math.abs(old - left) > 1) {
        button.animate(
          [{ transform: `translateX(${old - left}px)` }, { transform: "translateX(0)" }],
          { duration: SLIDE_MS, easing: SLIDE_EASING },
        );
      }
    });
    before.current = now;
  });
}

/** The apps section: pinned and running apps, reorderable by drag and drop. */
export function AppsList({ context, windows }: { context: BarContext; windows: WindowInfo[] }) {
  const { t } = useTranslation();
  const scoped =
    context.windows_scope === "monitor"
      ? windows.filter((window) => window.monitor_id === context.monitor_id)
      : windows;
  const entries = useMemo(
    () => buildApps(scoped, context.pinned, context.app_order),
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [windows, context.windows_scope, context.monitor_id, context.pinned, context.app_order],
  );

  // While dragging, the list is shown in the order it would have when dropped.
  const [preview, setPreview] = useState<string[] | null>(null);
  const [dragging, setDragging] = useState<{ key: string; offset: number } | null>(null);
  const drag = useRef<DragState | null>(null);
  const justDragged = useRef(false);

  useEffect(() => setPreview(null), [context.app_order, context.pinned]);
  const listRef = useRef<HTMLDivElement>(null);
  useSlide(listRef, dragging?.key);

  const shown = preview
    ? preview.flatMap((key) => entries.find((entry) => entry.key === key) ?? [])
    : entries;
  const visible = shown.slice(0, context.max_apps);
  const rest = shown.slice(context.max_apps);

  const onPointerDown = (event: PointerEvent<HTMLButtonElement>, entry: AppEntry, index: number) => {
    if (event.button !== 0) return;
    const button = event.currentTarget;
    const gap = parseFloat(getComputedStyle(button.parentElement as Element).columnGap) || 0;
    drag.current = {
      key: entry.key,
      startX: event.clientX,
      startIndex: index,
      slot: button.offsetWidth + gap,
      moved: false,
    };
    button.setPointerCapture(event.pointerId);
  };

  const onPointerMove = (event: PointerEvent<HTMLButtonElement>) => {
    const state = drag.current;
    if (!state) return;
    const dx = event.clientX - state.startX;
    if (!state.moved && Math.abs(dx) < DRAG_THRESHOLD) return;
    state.moved = true;
    const last = Math.min(entries.length, context.max_apps) - 1;
    const target = Math.min(Math.max(Math.round(state.startIndex + dx / state.slot), 0), last);
    const order = entries.map((entry) => entry.key).filter((key) => key !== state.key);
    order.splice(target, 0, state.key);
    setPreview(order);
    setDragging({ key: state.key, offset: dx - (target - state.startIndex) * state.slot });
  };

  const onPointerUp = () => {
    const state = drag.current;
    drag.current = null;
    setDragging(null);
    if (!state?.moved) return;
    // The click that follows a drag must not activate the app.
    justDragged.current = true;
    setTimeout(() => (justDragged.current = false), 0);
    if (preview) {
      void invoke("set_apps", {
        monitorId: context.monitor_id,
        pinned: context.pinned,
        appOrder: preview,
      });
    }
  };

  const showMenu = (event: React.MouseEvent<HTMLButtonElement>, entry: AppEntry) => {
    event.preventDefault();
    const rect = event.currentTarget.getBoundingClientRect();
    const payload: AppMenuPayload = {
      entry,
      monitorId: context.monitor_id,
      pinned: context.pinned,
      appOrder: shown.map((item) => item.key),
    };
    openPopup({
      key: `app-menu:${entry.key}`,
      kind: "app-menu",
      anchor_x: rect.left + rect.width / 2,
      width: 220,
      height: entry.windows.length > 0 ? 142 : 98,
      payload,
    });
  };

  const showOverflow = (event: React.MouseEvent<HTMLButtonElement>) => {
    const rect = event.currentTarget.getBoundingClientRect();
    openPopup({
      key: "apps-overflow",
      kind: "apps-overflow",
      anchor_x: rect.left + rect.width / 2,
      width: 260,
      height: Math.min(rest.length, 8) * 40 + 16,
      payload: { entries: rest },
    });
  };

  return (
    <div ref={listRef} className={styles.list}>
      {visible.map((entry, index) => (
        <AppButton
          key={entry.key}
          entry={entry}
          offset={dragging?.key === entry.key ? dragging.offset : 0}
          dragging={dragging?.key === entry.key}
          onPointerDown={(event) => onPointerDown(event, entry, index)}
          onPointerMove={onPointerMove}
          onPointerUp={onPointerUp}
          onClick={() => !justDragged.current && clickApp(entry)}
          onContextMenu={(event) => showMenu(event, entry)}
        />
      ))}
      {rest.length > 0 && (
        <BarButton label={t("bar.apps.more")} onClick={showOverflow}>
          <MoreIcon />
        </BarButton>
      )}
    </div>
  );
}
