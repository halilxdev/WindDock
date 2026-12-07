import { useEffect, type RefObject } from "react";

/**
 * The light on the glass: while the pointer is over the element, `--light-x` and `--light-y`
 * follow it and `data-lit` is set. The CSS draws the glow on the rim (see `.bar`), so nothing
 * moves and nothing is repainted while the mouse is elsewhere.
 */
export function usePointerLight(ref: RefObject<HTMLElement | null>) {
  useEffect(() => {
    const node = ref.current;
    if (!node) return;
    let frame = 0;
    let x = 0;
    let y = 0;
    const draw = () => {
      frame = 0;
      const box = node.getBoundingClientRect();
      node.style.setProperty("--light-x", `${Math.round(x - box.left)}px`);
      node.style.setProperty("--light-y", `${Math.round(y - box.top)}px`);
    };
    const move = (event: PointerEvent) => {
      x = event.clientX;
      y = event.clientY;
      node.dataset.lit = "";
      frame ||= requestAnimationFrame(draw);
    };
    // The position stays: the light fades out where the pointer left.
    const leave = () => delete node.dataset.lit;

    node.addEventListener("pointermove", move);
    node.addEventListener("pointerleave", leave);
    return () => {
      cancelAnimationFrame(frame);
      node.removeEventListener("pointermove", move);
      node.removeEventListener("pointerleave", leave);
    };
  }, [ref]);
}
