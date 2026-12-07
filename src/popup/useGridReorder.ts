import { useRef, useState, type CSSProperties, type MouseEvent, type PointerEvent } from "react";
import { nearestSlot } from "../bar/order";
import { useSlide } from "../ui/useSlide";

/** Pointer movement (px) before a press becomes a drag. */
const DRAG_THRESHOLD = 6;

interface Drag {
  key: string;
  startX: number;
  startY: number;
  /** Centre of each place, in display order, and the place the item started from. */
  slots: { x: number; y: number }[];
  from: number;
  moved: boolean;
  /** The order the items would have if dropped now. */
  keys: string[];
}

/**
 * Drag and drop reordering of a wrapping row of equal items (the pinned apps of the Start screen),
 * with the dock's animations. The items are placed with the CSS `order`, never moved in the page:
 * moving the held element would lose the pointer. Spread `bind(key)` on each item.
 */
export function useGridReorder(keys: string[], onReorder: (keys: string[]) => void) {
  const container = useRef<HTMLDivElement>(null);
  const drag = useRef<Drag | null>(null);
  const justDragged = useRef(false);
  const [held, setHeld] = useState<{ key: string; x: number; y: number; keys: string[] } | null>(null);
  useSlide(container, held?.key);
  const shown = held?.keys ?? keys;

  const onPointerDown = (event: PointerEvent<HTMLElement>, key: string) => {
    if (event.button !== 0 || !container.current) return;
    const centres = new Map<string, { x: number; y: number }>();
    container.current.querySelectorAll<HTMLElement>("[data-key]").forEach((item) => {
      centres.set(item.dataset.key as string, {
        x: item.offsetLeft + item.offsetWidth / 2,
        y: item.offsetTop + item.offsetHeight / 2,
      });
    });
    const slots = keys.flatMap((other) => centres.get(other) ?? []);
    if (slots.length !== keys.length) return;
    drag.current = {
      key,
      startX: event.clientX,
      startY: event.clientY,
      slots,
      from: keys.indexOf(key),
      moved: false,
      keys,
    };
    event.currentTarget.setPointerCapture(event.pointerId);
  };

  const onPointerMove = (event: PointerEvent<HTMLElement>) => {
    const state = drag.current;
    if (!state) return;
    const dx = event.clientX - state.startX;
    const dy = event.clientY - state.startY;
    if (!state.moved && Math.hypot(dx, dy) < DRAG_THRESHOLD) return;
    state.moved = true;
    const start = state.slots[state.from];
    const target = nearestSlot(state.slots, { x: start.x + dx, y: start.y + dy });
    const next = state.keys.filter((other) => other !== state.key);
    next.splice(target, 0, state.key);
    state.keys = next;
    // The offset is from the place the item now has, not the one it started from.
    const place = state.slots[target];
    setHeld({ key: state.key, x: dx - (place.x - start.x), y: dy - (place.y - start.y), keys: next });
  };

  const release = (save: boolean) => {
    const state = drag.current;
    drag.current = null;
    setHeld(null);
    if (!state?.moved) return;
    // The click that follows a drag must not open the app.
    justDragged.current = true;
    setTimeout(() => (justDragged.current = false), 0);
    if (save && state.keys.some((key, index) => key !== keys[index])) onReorder(state.keys);
  };

  const bind = (key: string) => ({
    "data-key": key,
    "data-dragging": held?.key === key || undefined,
    style: {
      order: shown.indexOf(key),
      transform: held?.key === key ? `translate(${held.x}px, ${held.y}px)` : undefined,
    } as CSSProperties,
    onPointerDown: (event: PointerEvent<HTMLElement>) => onPointerDown(event, key),
    onPointerMove,
    onPointerUp: () => release(true),
    onPointerCancel: () => release(false),
    onClickCapture: (event: MouseEvent<HTMLElement>) => {
      if (justDragged.current) event.stopPropagation();
    },
  });

  return { container, bind };
}
