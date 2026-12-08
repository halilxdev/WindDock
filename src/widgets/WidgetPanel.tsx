import { invoke } from "@tauri-apps/api/core";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { Fragment, useEffect, useRef, useState, type MouseEvent, type ReactElement } from "react";
import type { WidgetContext } from "../types";
import { openDockMenu } from "../bar/apps";
import { useDockVisible } from "../bar/useDockVisible";
import { useAdaptiveLook } from "../ui/useAdaptiveLook";
import { useGlass } from "../ui/useGlass";
import { useLightSweep } from "../ui/useLightSweep";
import { usePointerLight } from "../ui/usePointerLight";
import { Batteries } from "./Batteries";
import { FocusTimer } from "./FocusTimer";
import { SystemMeters } from "./SystemMeters";
import { WeatherSection } from "./WeatherSection";
import styles from "./WidgetPanel.module.css";

/** Pointer travel (on screen) under which a press is a click, not the start of a drag. */
const CLICK_SLOP = 4;

/** The widget context: asked once, then updated by the backend. */
function useWidgetContext(sidebar: boolean): WidgetContext | null {
  const [context, setContext] = useState<WidgetContext | null>(null);
  useEffect(() => {
    const unlisten = getCurrentWebviewWindow().listen<WidgetContext>("widget-context", (event) =>
      setContext(event.payload),
    );
    void invoke<WidgetContext | null>(sidebar ? "sidebar_context" : "widget_context").then(
      (initial) => initial && setContext(initial),
    );
    return () => void unlisten.then((off) => off());
  }, [sidebar]);
  return context;
}

/**
 * A widget dock: a small dock on the line of the dock, holding one widget or all those of its
 * monitor. Dragged along the line like the dock, or to another monitor (the backend moves the
 * window); a click on a section does what that widget offers.
 *
 * As a `sidebar`, the same widgets stand in a thin column at the side of the monitor, the
 * dock turned a quarter: the window hugs their height, and it stays where it is.
 */
export function WidgetPanel({ sidebar = false }: { sidebar?: boolean }) {
  const context = useWidgetContext(sidebar);
  // Same enter and exit animation as the dock (the CSS of `.bar[data-hidden]`).
  const visible = useDockVisible(context?.auto_hide);
  const root = useRef<HTMLDivElement>(null);
  // Where the press started: the end of a drag also fires a click.
  const pressed = useRef(0);
  usePointerLight(root);
  useAdaptiveLook(root);
  useLightSweep(root);
  useGlass(root, context?.auto_hide);

  // The window hugs the content, like the dock: its width, or the height of a sidebar.
  useEffect(() => {
    const node = root.current;
    if (!node) return;
    const send = () =>
      void (sidebar
        ? invoke("set_sidebar_height", { height: node.offsetHeight })
        : invoke("set_widget_width", { width: node.offsetWidth }));
    const observer = new ResizeObserver(send);
    observer.observe(node);
    send();
    return () => observer.disconnect();
  }, [sidebar]);

  // A sidebar does not move: every press is a click.
  const isClick = (event: MouseEvent) =>
    sidebar || Math.abs(event.screenX - pressed.current) <= CLICK_SLOP;

  const sections: ReactElement[] = (context?.widgets ?? []).map((kind) => {
    switch (kind) {
      case "weather":
        return <WeatherSection key={kind} place={context?.place ?? null} isClick={isClick} />;
      case "system":
        return (
          <SystemMeters
            key={kind}
            visible={visible}
            meters={context?.system_meters ?? ["processor", "memory"]}
            disk={context?.system_disk ?? null}
            isClick={isClick}
          />
        );
      case "batteries":
        return <Batteries key={kind} isClick={isClick} />;
      case "timer":
        return (
          <FocusTimer
            key={kind}
            monitorId={context?.monitor_id ?? ""}
            settings={context?.timer ?? { enabled: true, minutes: 25, sound: true }}
            isClick={isClick}
          />
        );
    }
  });

  return (
    <div
      ref={root}
      className={styles.panel}
      data-orientation={context?.orientation}
      data-hidden={!visible || undefined}
      data-compact={context?.compact || undefined}
      data-sidebar={context?.sidebar ?? undefined}
      onPointerDown={(event) => {
        if (event.button !== 0 || sidebar) return;
        pressed.current = event.screenX;
        void invoke("start_widget_drag");
      }}
      onContextMenu={openDockMenu}
    >
      {sections.map((section, index) => (
        <Fragment key={section.key}>
          {index > 0 && <div className={styles.divider} />}
          {section}
        </Fragment>
      ))}
    </div>
  );
}
