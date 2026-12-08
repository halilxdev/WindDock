import { invoke } from "@tauri-apps/api/core";
import {
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
  type CSSProperties,
  type PointerEvent,
  type RefObject,
} from "react";
import { useTranslation } from "react-i18next";
import { BarButton } from "./BarButton";
import { MoreIcon } from "./icons";
import {
  buildApps,
  canLaunch,
  clickApp,
  needsAttention,
  openNewWindow,
  openPopup,
  type AppEntry,
  type AppMenuPayload,
} from "./apps";
import { useHoverPreview } from "./useHoverPreview";
import { useIcon } from "./useIcon";
import { useDockWave } from "./useDockWave";
import { useSlide } from "../ui/useSlide";
import type { BarContext, WindowInfo } from "../types";
import styles from "./AppsList.module.css";

/** Pointer movement (px) before a press becomes a drag. */
const DRAG_THRESHOLD = 6;
/** How long the dock takes to assemble itself when it appears (ms). */
const INTRO_MS = 900;
/** How long an app may hop before we stop waiting for its window (ms). */
const LAUNCH_TIMEOUT_MS = 8000;

/** How long a running app hops when asked for one more window, in milliseconds (a single-window
 *  app would never show it). */
const NEW_WINDOW_HOP_MS = 1500;

/** The app hopping because one more window was asked for. */
function useHopOnce() {
  const [key, setKey] = useState<string | null>(null);
  useEffect(() => {
    if (!key) return;
    const timer = globalThis.setTimeout(() => setKey(null), NEW_WINDOW_HOP_MS);
    return () => globalThis.clearTimeout(timer);
  }, [key]);
  return [key, setKey] as const;
}

/**
 * The apps being launched: from the click until a window of theirs shows, on **any** monitor (an
 * app launched from this dock may open on another one). `all` holds every window; each key
 * remembers how many the app had at the click.
 */
function useLaunching(all: AppEntry[]) {
  const [launching, setLaunching] = useState<Record<string, number>>({});

  useEffect(() => {
    setLaunching((before) => {
      const done = Object.keys(before).filter((key) => {
        const windows = all.find((entry) => entry.key === key)?.windows ?? [];
        // A new window, or a single-window app already open elsewhere coming forward.
        return windows.length > before[key] || windows.some((window) => window.active);
      });
      if (done.length === 0) return before;
      return Object.fromEntries(Object.entries(before).filter(([key]) => !done.includes(key)));
    });
  }, [all]);

  useEffect(() => {
    if (Object.keys(launching).length === 0) return;
    const timer = globalThis.setTimeout(() => setLaunching({}), LAUNCH_TIMEOUT_MS);
    return () => globalThis.clearTimeout(timer);
  }, [launching]);

  const start = (key: string) => {
    const count = all.find((entry) => entry.key === key)?.windows.length ?? 0;
    setLaunching((keys) => (key in keys ? keys : { ...keys, [key]: count }));
  };
  return [launching, start] as const;
}

/**
 * How many apps the dock shows: at most `max`, and never so many that the dock outgrows its
 * monitor (a narrow portrait screen, a large scale). The others go to the "more" button.
 */
function useFittingApps(list: RefObject<HTMLDivElement | null>, count: number, max: number, maxWidth: number) {
  const [fit, setFit] = useState(max);
  useLayoutEffect(() => {
    const node = list.current;
    const dock = node?.parentElement;
    if (!node || !dock) return;
    const measure = () => {
      const button = node.querySelector<HTMLElement>("[data-key]");
      if (!button || !(maxWidth > 0)) return setFit(max);
      const gap = parseFloat(getComputedStyle(node).columnGap) || 0;
      // What the other sections take does not depend on how many apps are shown.
      const room = maxWidth - (dock.offsetWidth - node.offsetWidth);
      const slots = Math.floor((room + gap) / (button.offsetWidth + gap));
      // When something is left out, one slot goes to the "more" button.
      setFit(count <= Math.min(max, slots) ? max : Math.max(1, Math.min(max, slots - 1)));
    };
    measure();
    // The dock also changes when the media player opens or a device appears.
    const observer = new ResizeObserver(measure);
    observer.observe(dock);
    return () => observer.disconnect();
  }, [list, count, max, maxWidth]);
  return fit;
}

/** True for a moment after the first render. */
function useIntro() {
  const [intro, setIntro] = useState(true);
  useEffect(() => {
    const timer = globalThis.setTimeout(() => setIntro(false), INTRO_MS);
    return () => globalThis.clearTimeout(timer);
  }, []);
  return intro;
}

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
  index,
  offset,
  dragging,
  launching,
  onPointerDown,
  onPointerMove,
  onPointerUp,
  onClick,
  onNewWindow,
  onContextMenu,
}: {
  entry: AppEntry;
  index: number;
  offset: number;
  dragging: boolean;
  launching: boolean;
  onPointerDown: (event: PointerEvent<HTMLButtonElement>) => void;
  onPointerMove: (event: PointerEvent<HTMLButtonElement>) => void;
  onPointerUp: (event: PointerEvent<HTMLButtonElement>) => void;
  onClick: (event: React.MouseEvent<HTMLButtonElement>) => void;
  /** Middle click, as on the Windows taskbar. */
  onNewWindow: () => void;
  onContextMenu: (event: React.MouseEvent<HTMLButtonElement>) => void;
}) {
  const { t } = useTranslation();
  const icon = useIcon(entry.iconKey);
  const hover = useHoverPreview(entry.key, entry.windows.length, !dragging);
  const attention = needsAttention(entry);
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
      data-launching={launching || undefined}
      data-attention={attention || undefined}
      style={{ "--index": index, transform: offset ? `translateX(${offset}px)` : undefined } as CSSProperties}
      data-key={entry.key}
      // A running app shows its preview instead of a tooltip, which would cover it.
      title={entry.windows.length === 0 ? entry.name : undefined}
      aria-label={attention ? t("bar.apps.attention", { name: entry.name }) : entry.name}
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
      // The middle button must not start scrolling the page.
      onMouseDown={(event) => event.button === 1 && event.preventDefault()}
      onAuxClick={(event) => event.button === 1 && onNewWindow()}
      onContextMenu={onContextMenu}
    >
      {icon && <img className={styles.icon} src={icon} alt="" draggable={false} />}
    </button>
  );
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
  // The same apps with their windows on every monitor.
  const everywhere = useMemo(
    () => buildApps(windows, context.pinned, context.app_order),
    [windows, context.pinned, context.app_order],
  );

  // While dragging, the list is shown in the order it would have when dropped.
  const [preview, setPreview] = useState<string[] | null>(null);
  const [dragging, setDragging] = useState<{ key: string; offset: number } | null>(null);
  const drag = useRef<DragState | null>(null);
  const justDragged = useRef(false);

  useEffect(() => setPreview(null), [context.app_order, context.pinned]);
  const listRef = useRef<HTMLDivElement>(null);
  // The apps left out for lack of room still exist: only a closed one fades away.
  useSlide(listRef, dragging?.key, entries.map((entry) => entry.key));
  useDockWave(listRef, !dragging);
  const [launching, startLaunch] = useLaunching(everywhere);
  const [hopping, hop] = useHopOnce();
  /** One more window of a running app; a closed one is launched as by a click. */
  const newWindow = (entry: AppEntry) => {
    if (!canLaunch(entry)) return;
    if (entry.windows.length === 0) startLaunch(entry.key);
    else hop(entry.key);
    openNewWindow(entry);
  };
  const intro = useIntro();
  const fit = useFittingApps(listRef, entries.length, context.max_apps, context.max_width);

  const shown = preview
    ? preview.flatMap((key) => entries.find((entry) => entry.key === key) ?? [])
    : entries;
  const visible = shown.slice(0, fit);
  const rest = shown.slice(fit);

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
    const last = Math.min(entries.length, fit) - 1;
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
      width: 230,
      height: 220,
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
    <div ref={listRef} className={styles.list} data-apps data-intro={intro || undefined}>
      {visible.map((entry, index) => (
        <AppButton
          key={entry.key}
          entry={entry}
          index={index}
          offset={dragging?.key === entry.key ? dragging.offset : 0}
          dragging={dragging?.key === entry.key}
          launching={entry.key in launching || hopping === entry.key}
          onPointerDown={(event) => onPointerDown(event, entry, index)}
          onPointerMove={onPointerMove}
          onPointerUp={onPointerUp}
          onClick={(event) => {
            if (justDragged.current) return;
            if (event.shiftKey) return newWindow(entry);
            if (entry.windows.length === 0) startLaunch(entry.key);
            clickApp(entry);
          }}
          onNewWindow={() => newWindow(entry)}
          onContextMenu={(event) => showMenu(event, entry)}
        />
      ))}
      {rest.length > 0 && (
        <BarButton label={t("bar.apps.more")} data-attention={rest.some(needsAttention) || undefined} onClick={showOverflow}>
          <MoreIcon />
        </BarButton>
      )}
    </div>
  );
}
