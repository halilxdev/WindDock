// A map in the dark: the contour lines of an invisible relief, one of them lit in blue.
import { glow, grain, noise, unit, vertical, type Ctx } from "../paint";

const ACCENT_LEVEL = 0.6;

export function contours(ctx: Ctx, width: number, height: number) {
  const u = unit(width, height);
  const broad = noise(41);
  const fine = noise(42);

  vertical(ctx, width, 0, height, [
    [0, "#181b22"],
    [1, "#0a0b0f"],
  ]);
  glow(ctx, width * 0.76, height * 0.2, 940 * u, "104, 138, 208", 0.15);
  glow(ctx, width * 0.34, height * 0.96, 720 * u, "128, 100, 190", 0.1);

  // The relief, sampled on a grid.
  // At least three pixels, or the lines of a thumbnail break into dots.
  const cell = Math.max(3, 7 * u);
  const columns = Math.ceil(width / cell) + 1;
  const rows = Math.ceil(height / cell) + 1;
  const relief = new Float32Array(columns * rows);
  for (let row = 0; row < rows; row++) {
    for (let column = 0; column < columns; column++) {
      const x = (column * cell) / (440 * u);
      const y = (row * cell) / (440 * u);
      relief[row * columns + column] = broad(x, y) * 0.8 + fine(x * 2.3, y * 2.3) * 0.2;
    }
  }

  /** One contour line, by marching over the squares of the grid. */
  const trace = (level: number) => {
    const line = new Path2D();
    for (let row = 0; row < rows - 1; row++) {
      for (let column = 0; column < columns - 1; column++) {
        const a = relief[row * columns + column];
        const b = relief[row * columns + column + 1];
        const c = relief[(row + 1) * columns + column + 1];
        const d = relief[(row + 1) * columns + column];
        const corners = (a > level ? 8 : 0) | (b > level ? 4 : 0) | (c > level ? 2 : 0) | (d > level ? 1 : 0);
        if (corners === 0 || corners === 15) continue;
        const x = column * cell;
        const y = row * cell;
        const part = (from: number, to: number) => (cell * (level - from)) / (to - from);
        const top = (): [number, number] => [x + part(a, b), y];
        const right = (): [number, number] => [x + cell, y + part(b, c)];
        const bottom = (): [number, number] => [x + part(d, c), y + cell];
        const left = (): [number, number] => [x, y + part(a, d)];
        const join = (from: () => [number, number], to: () => [number, number]) => {
          line.moveTo(...from());
          line.lineTo(...to());
        };
        if (corners === 1 || corners === 14) join(left, bottom);
        else if (corners === 2 || corners === 13) join(bottom, right);
        else if (corners === 3 || corners === 12) join(left, right);
        else if (corners === 4 || corners === 11) join(top, right);
        else if (corners === 6 || corners === 9) join(top, bottom);
        else if (corners === 7 || corners === 8) join(left, top);
        else if (corners === 5) {
          join(left, top);
          join(bottom, right);
        } else {
          join(top, right);
          join(left, bottom);
        }
      }
    }
    return line;
  };

  ctx.lineCap = "round";
  for (let index = 0; index < 20; index++) {
    const major = index % 5 === 0;
    ctx.strokeStyle = `rgba(184, 204, 238, ${major ? 0.2 : 0.085})`;
    ctx.lineWidth = Math.max(0.6, (major ? 1.8 : 1.1) * u);
    ctx.stroke(trace(0.16 + index * 0.036));
  }

  const lit = trace(ACCENT_LEVEL);
  /** The light falls on one part of the line and fades away from it. */
  const falling = (rgb: string, alpha: number) => {
    const [x, y] = [width * 0.68, height * 0.6];
    const light = ctx.createRadialGradient(x, y, 0, x, y, Math.max(width, height) * 0.6);
    light.addColorStop(0, `rgba(${rgb}, ${alpha})`);
    light.addColorStop(0.55, `rgba(${rgb}, ${alpha * 0.7})`);
    light.addColorStop(1, `rgba(${rgb}, ${alpha * 0.06})`);
    return light;
  };
  ctx.save();
  ctx.strokeStyle = falling("76, 157, 255", 0.18);
  ctx.lineWidth = 9 * u;
  ctx.stroke(lit);
  ctx.strokeStyle = falling("116, 182, 255", 0.92);
  ctx.lineWidth = Math.max(0.8, 2 * u);
  ctx.shadowColor = "rgba(76, 157, 255, 0.9)";
  ctx.shadowBlur = 14 * u;
  ctx.stroke(lit);
  ctx.restore();

  // Calmer on the left, where desktop icons live.
  const calm = ctx.createLinearGradient(0, 0, width * 0.5, 0);
  calm.addColorStop(0, "rgba(12, 13, 17, 0.72)");
  calm.addColorStop(1, "rgba(12, 13, 17, 0)");
  ctx.fillStyle = calm;
  ctx.fillRect(0, 0, width * 0.5, height);

  grain(ctx, width, height, 0.03);
}
