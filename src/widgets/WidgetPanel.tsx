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
function useWidgetContext(): WidgetContext | null {
  const [context, setContext] = useState<WidgetContext | null>(null);
  useEffect(() => {
    const unlisten = getCurrentWebviewWindow().listen<WidgetContext>("widget-context", (event) =>
      setContext(event.payload),
    );
    void invoke<WidgetContext | null>("widget_context").then((initial) => initial && setContext(initial));
    return () => void unlisten.then((off) => off());
  }, []);
  return context;
}

/**
 * The widget window of a monitor: a small dock next to the dock, one section per widget turned
 * on. Dragged sideways like the dock (the backend moves the window); a click on a section does
 * what that widget offers.
 */
export function WidgetPanel() {
  const context = useWidgetContext();
  // Same enter and exit animation as the dock (the CSS of `.bar[data-hidden]`).
  const visible = useDockVisible(context?.auto_hide);
  const root = useRef<HTMLDivElement>(null);
  // Where the press started: the end of a drag also fires a click.
  const pressed = useRef(0);
  usePointerLight(root);
  useAdaptiveLook(root);
  useLightSweep(root);
  useGlass(root, context?.auto_hide);

  // The window hugs the content, like the dock.
  useEffect(() => {
    const node = root.current;
    if (!node) return;
    const send = () => void invoke("set_widget_width", { width: node.offsetWidth });
    const observer = new ResizeObserver(send);
    observer.observe(node);
    send();
    return () => observer.disconnect();
  }, []);

  const isClick = (event: MouseEvent) => Math.abs(event.screenX - pressed.current) <= CLICK_SLOP;

  const sections: ReactElement[] = [];
  if (context?.weather) sections.push(<WeatherSection key="weather" place={context.place} isClick={isClick} />);
  if (context?.system) sections.push(<SystemMeters key="system" visible={visible} isClick={isClick} />);
  if (context?.batteries) sections.push(<Batteries key="batteries" isClick={isClick} />);
  if (context?.timer) {
    sections.push(<FocusTimer key="timer" monitorId={context.monitor_id} settings={context.timer} isClick={isClick} />);
  }

  return (
    <div
      ref={root}
      className={styles.panel}
      data-orientation={context?.orientation}
      data-hidden={!visible || undefined}
      data-compact={context?.compact || undefined}
      onPointerDown={(event) => {
        if (event.button !== 0) return;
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
