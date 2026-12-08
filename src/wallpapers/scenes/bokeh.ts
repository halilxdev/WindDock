// A city at night, out of focus: lights in the distance, a few drifting close to the lens.
import { glow, grain, random, unit, vertical, vignette, type Ctx } from "../paint";

/** `r, g, b` of the signs and lamps. */
const LIGHTS = ["255, 61, 154", "54, 216, 255", "255, 181, 71", "155, 107, 255", "255, 238, 214"];

export function bokeh(ctx: Ctx, width: number, height: number) {
  const u = unit(width, height);
  const next = random(37);
  const color = () => LIGHTS[Math.floor(next() * LIGHTS.length)];
  /** More of them towards the right: the left stays calm for desktop icons. */
  const across = () => width * next() ** 0.72;
  const horizon = height * 0.7;

  vertical(ctx, width, 0, height, [
    [0, "#05040c"],
    [0.6, "#120a22"],
    [0.72, "#26102f"],
    [1, "#0a0712"],
  ]);
  glow(ctx, width * 0.72, horizon, 760 * u, "255, 61, 154", 0.2);
  glow(ctx, width * 0.3, horizon, 640 * u, "54, 150, 255", 0.14);

  /** A lens disc: flat, with a slightly brighter edge. */
  const disc = (x: number, y: number, radius: number, rgb: string, alpha: number) => {
    const fill = ctx.createRadialGradient(x, y, 0, x, y, radius);
    fill.addColorStop(0, `rgba(${rgb}, ${alpha * 0.72})`);
    fill.addColorStop(0.8, `rgba(${rgb}, ${alpha * 0.86})`);
    fill.addColorStop(0.92, `rgba(${rgb}, ${alpha})`);
    fill.addColorStop(1, `rgba(${rgb}, 0)`);
    ctx.fillStyle = fill;
    ctx.beginPath();
    ctx.arc(x, y, radius, 0, Math.PI * 2);
    ctx.fill();
  };

  ctx.globalCompositeOperation = "lighter";
  const far = Math.round(width / u / 4.5);
  for (let light = 0; light < far; light++) {
    const y = horizon + (next() + next() - 1) * height * 0.13;
    disc(across(), y, (4 + next() ** 2 * 20) * u, color(), 0.1 + next() * 0.45);
  }
  // Their reflections on a wet street.
  for (let streak = 0; streak < 70; streak++) {
    const x = across();
    const y = horizon + height * (0.05 + next() * 0.2);
    const long = (40 + next() * 170) * u;
    const rgb = color();
    const fade = ctx.createLinearGradient(0, y, 0, y + long);
    fade.addColorStop(0, `rgba(${rgb}, 0)`);
    fade.addColorStop(0.35, `rgba(${rgb}, ${0.05 + next() * 0.13})`);
    fade.addColorStop(1, `rgba(${rgb}, 0)`);
    ctx.fillStyle = fade;
    ctx.fillRect(x, y, (2 + next() * 6) * u, long);
  }
  // Close to the lens: the coloured ones only, a white disc that large would read as a spot.
  for (let light = 0; light < 22; light++) {
    const y = height * (0.18 + next() * 0.72);
    const rgb = LIGHTS[Math.floor(next() * (LIGHTS.length - 1))];
    disc(across(), y, (36 + next() ** 2 * 96) * u, rgb, 0.05 + next() * 0.12);
  }
  ctx.globalCompositeOperation = "source-over";

  vignette(ctx, width, height, 0.55);
  grain(ctx, width, height, 0.03);
}
