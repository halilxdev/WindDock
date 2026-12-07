import { useEffect, type RefObject } from "react";

/**
 * How much of the theme's magnification fits (0 to 1): the window of the dock keeps only a
 * small margin above it, and a theme with large icons would have them cut at its edge.
 */
function share(button: HTMLElement, style: CSSStyleDeclaration): number {
  const icon = button.firstElementChild as HTMLElement | null;
  const scale = parseFloat(style.getPropertyValue("--icon-hover-scale")) || 1;
  if (!icon?.offsetHeight || scale <= 1) return 1;
  const lift = parseFloat(style.getPropertyValue("--icon-lift")) || 0;
  // From the top of the window to the bottom edge of the icon, which it grows from.
  const bottom = button.getBoundingClientRect().top + icon.offsetTop + icon.offsetHeight;
  const largest = (bottom + lift) / icon.offsetHeight;
  return Math.min(Math.max((largest - 1) / (scale - 1), 0), 1);
}

/**
 * The magnification wave of the dock apps: while the pointer is over the list, each button gets
 * `--wave` (0 to 1) from its distance to the pointer, and the CSS turns it into size and lift.
 * The reach, in icon slots, comes from the theme (`--icon-wave-radius`; 0 magnifies only the
 * hovered icon). Written straight to the DOM: a React render per pointer move would be wasteful.
 */
export function useDockWave(list: RefObject<HTMLElement | null>, enabled: boolean) {
  useEffect(() => {
    const node = list.current;
    if (!node || !enabled) return;
    // Windows asks for fewer animations: no wave (the CSS keeps a plain hover cue).
    const calm = window.matchMedia("(prefers-reduced-motion: reduce)");
    let frame = 0;
    let pointer = 0;

    const apps = () => Array.from(node.querySelectorAll<HTMLElement>("[data-key]"));
    const reset = () => {
      cancelAnimationFrame(frame);
      frame = 0;
      delete node.dataset.waving;
      for (const app of apps()) app.style.removeProperty("--wave");
    };
    const draw = () => {
      frame = 0;
      const buttons = apps();
      if (buttons.length === 0) return;
      const style = getComputedStyle(node);
      const slot = buttons[0].offsetWidth + (parseFloat(style.columnGap) || 0);
      const reach = parseFloat(style.getPropertyValue("--icon-wave-radius")) || 0;
      const left = node.getBoundingClientRect().left;
      const room = share(buttons[0], style);
      for (const button of buttons) {
        // The place in the layout: a transform (drag, slide) must not move the wave.
        const distance = Math.abs(pointer - left - button.offsetLeft - button.offsetWidth / 2) / slot;
        const wave =
          reach <= 0
            ? Number(distance < 0.5)
            : distance < reach
              ? Math.cos((distance / reach) * (Math.PI / 2)) ** 2
              : 0;
        button.style.setProperty("--wave", (wave * room).toFixed(3));
      }
    };
    const move = (event: PointerEvent) => {
      if (calm.matches) return;
      pointer = event.clientX;
      node.dataset.waving = "";
      frame ||= requestAnimationFrame(draw);
    };

    node.addEventListener("pointermove", move);
    node.addEventListener("pointerleave", reset);
    return () => {
      node.removeEventListener("pointermove", move);
      node.removeEventListener("pointerleave", reset);
      reset();
    };
  }, [list, enabled]);
}
