// Small tools of the drawn wallpapers. Everything is seeded and sized from the picture itself,
// so that a scene looks the same in a thumbnail and on a 5K screen.

export type Ctx = CanvasRenderingContext2D;

/** The unit of the scenes: a thousandth of the short side, whatever the orientation. */
export const unit = (width: number, height: number) => Math.min(width, height) / 1000;

/** A seeded generator in [0, 1[ (mulberry32). */
export function random(seed: number): () => number {
  let state = seed >>> 0;
  return () => {
    state = (state + 0x6d2b79f5) >>> 0;
    let value = state;
    value = Math.imul(value ^ (value >>> 15), value | 1);
    value ^= value + Math.imul(value ^ (value >>> 7), value | 61);
    return ((value ^ (value >>> 14)) >>> 0) / 4294967296;
  };
}

const smooth = (t: number) => t * t * (3 - 2 * t);
const mix = (a: number, b: number, t: number) => a + (b - a) * t;

/** Smooth 2D value noise in [0, 1], one cell per unit of its arguments. */
export function noise(seed: number): (x: number, y: number) => number {
  const next = random(seed);
  const values = Array.from({ length: 256 }, next);
  const order = Array.from({ length: 256 }, (_, index) => index);
  for (let index = order.length - 1; index > 0; index--) {
    const other = Math.floor(next() * (index + 1));
    [order[index], order[other]] = [order[other], order[index]];
  }
  const at = (x: number, y: number) => values[(order[x & 255] + y) & 255];
  return (x, y) => {
    const left = Math.floor(x);
    const top = Math.floor(y);
    const across = smooth(x - left);
    const down = smooth(y - top);
    return mix(
      mix(at(left, top), at(left + 1, top), across),
      mix(at(left, top + 1), at(left + 1, top + 1), across),
      down,
    );
  };
}

/** A vertical gradient filling the picture from `top` to `bottom`. */
export function vertical(ctx: Ctx, width: number, top: number, bottom: number, stops: [number, string][]) {
  const gradient = ctx.createLinearGradient(0, top, 0, bottom);
  for (const [at, color] of stops) gradient.addColorStop(at, color);
  ctx.fillStyle = gradient;
  ctx.fillRect(0, top, width, bottom - top);
}

/** A soft round light: `color` is `r, g, b`. */
export function glow(ctx: Ctx, x: number, y: number, radius: number, color: string, alpha: number) {
  const gradient = ctx.createRadialGradient(x, y, 0, x, y, radius);
  gradient.addColorStop(0, `rgba(${color}, ${alpha})`);
  gradient.addColorStop(0.45, `rgba(${color}, ${alpha * 0.4})`);
  gradient.addColorStop(1, `rgba(${color}, 0)`);
  ctx.fillStyle = gradient;
  ctx.fillRect(x - radius, y - radius, radius * 2, radius * 2);
}

/** Darker corners, to settle the eye towards the middle. */
export function vignette(ctx: Ctx, width: number, height: number, alpha: number) {
  const reach = Math.hypot(width, height) / 2;
  const gradient = ctx.createRadialGradient(width / 2, height / 2, reach * 0.45, width / 2, height / 2, reach);
  gradient.addColorStop(0, "rgba(0, 0, 0, 0)");
  gradient.addColorStop(1, `rgba(0, 0, 0, ${alpha})`);
  ctx.fillStyle = gradient;
  ctx.fillRect(0, 0, width, height);
}

/** A canvas of the given size, with its context. */
export function canvas(width: number, height: number): [HTMLCanvasElement, Ctx] {
  const element = document.createElement("canvas");
  element.width = Math.max(1, Math.round(width));
  element.height = Math.max(1, Math.round(height));
  const context = element.getContext("2d");
  if (!context) throw new Error("no drawing surface");
  context.imageSmoothingQuality = "high";
  return [element, context];
}

/** A fine grain over the whole picture: it keeps wide dark gradients from banding. */
export function grain(ctx: Ctx, width: number, height: number, amount: number) {
  const size = 256;
  const [tile, draw] = canvas(size, size);
  const pixels = draw.createImageData(size, size);
  const next = random(7);
  for (let index = 0; index < pixels.data.length; index += 4) {
    const value = Math.floor(next() * 256);
    pixels.data[index] = value;
    pixels.data[index + 1] = value;
    pixels.data[index + 2] = value;
    pixels.data[index + 3] = 255;
  }
  draw.putImageData(pixels, 0, 0);
  const pattern = ctx.createPattern(tile, "repeat");
  if (!pattern) return;
  ctx.save();
  ctx.globalAlpha = amount;
  ctx.fillStyle = pattern;
  ctx.fillRect(0, 0, width, height);
  ctx.restore();
}
