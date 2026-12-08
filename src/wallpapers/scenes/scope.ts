// An amber oscilloscope: its graticule, and a figure whose glow lingers on the screen.
import { grain, unit, vignette, type Ctx } from "../paint";

export function scope(ctx: Ctx, width: number, height: number) {
  const u = unit(width, height);
  const tall = height > width;
  const x0 = width * (tall ? 0.5 : 0.62);
  const y0 = height * (tall ? 0.44 : 0.48);

  const screen = ctx.createRadialGradient(x0, y0, 0, x0, y0, Math.max(width, height) * 0.7);
  screen.addColorStop(0, "#1d1204");
  screen.addColorStop(1, "#070401");
  ctx.fillStyle = screen;
  ctx.fillRect(0, 0, width, height);

  const square = 100 * u;
  const thin = Math.max(0.6, 1.2 * u);
  ctx.fillStyle = "rgba(255, 170, 40, 0.075)";
  for (let x = x0 % square; x < width; x += square) ctx.fillRect(x, 0, thin, height);
  for (let y = y0 % square; y < height; y += square) ctx.fillRect(0, y, width, thin);
  // The two axes, with their ticks.
  ctx.fillStyle = "rgba(255, 170, 40, 0.17)";
  ctx.fillRect(x0, 0, thin, height);
  ctx.fillRect(0, y0, width, thin);
  for (let x = x0 % (square / 5); x < width; x += square / 5) ctx.fillRect(x, y0 - 5 * u, thin, 10 * u);
  for (let y = y0 % (square / 5); y < height; y += square / 5) ctx.fillRect(x0 - 5 * u, y, 10 * u, thin);

  // A 3:2 Lissajous figure; the faint copies are where the beam has just been.
  const radiusX = tall ? width * 0.4 : height * 0.5;
  const radiusY = tall ? height * 0.2 : height * 0.33;
  ctx.lineJoin = "round";
  for (let age = 12; age >= 0; age--) {
    ctx.beginPath();
    for (let step = 0; step <= 720; step++) {
      const t = (step / 720) * Math.PI * 2;
      const x = x0 + radiusX * Math.sin(3 * t + Math.PI / 2 - age * 0.05);
      const y = y0 + radiusY * Math.sin(2 * t);
      if (step === 0) ctx.moveTo(x, y);
      else ctx.lineTo(x, y);
    }
    const head = age === 0;
    ctx.strokeStyle = head ? "rgba(255, 196, 92, 0.95)" : `rgba(255, 158, 30, ${0.2 * (1 - age / 13)})`;
    ctx.lineWidth = Math.max(0.8, (head ? 3 : 2.2) * u);
    ctx.shadowColor = "rgba(255, 146, 18, 0.95)";
    ctx.shadowBlur = head ? 30 * u : 0;
    ctx.stroke();
  }
  ctx.shadowBlur = 0;

  // Scan lines.
  ctx.fillStyle = "rgba(0, 0, 0, 0.2)";
  const line = Math.max(2, Math.round(3.5 * u));
  for (let y = 0; y < height; y += line) ctx.fillRect(0, y, width, Math.max(1, Math.round(u)));

  vignette(ctx, width, height, 0.6);
  grain(ctx, width, height, 0.035);
}
