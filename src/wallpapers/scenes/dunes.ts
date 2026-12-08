// Dusk over sand: a low sun, then dunes from hazy far ones to dark near ones.
import { glow, grain, random, unit, vertical, type Ctx } from "../paint";

/** From the farthest layer to the nearest: colours, height of the crests and distance between
 *  them (in units), and where the layer starts between the horizon and the bottom. */
const LAYERS = [
  { top: "#dc8470", bottom: "#b05a73", rise: 0.02, height: 28, spacing: 560, rim: 0.34 },
  { top: "#b3546d", bottom: "#833c67", rise: 0.12, height: 50, spacing: 700, rim: 0.28 },
  { top: "#873860", bottom: "#552553", rise: 0.27, height: 76, spacing: 860, rim: 0.22 },
  { top: "#59264d", bottom: "#33173b", rise: 0.47, height: 110, spacing: 1050, rim: 0.16 },
  { top: "#321536", bottom: "#150920", rise: 0.76, height: 132, spacing: 1380, rim: 0.1 },
];

export function dunes(ctx: Ctx, width: number, height: number) {
  const u = unit(width, height);
  const tall = height > width;
  const next = random(11);
  const horizon = height * (tall ? 0.6 : 0.55);

  vertical(ctx, width, 0, horizon, [
    [0, "#14143a"],
    [0.42, "#3a2862"],
    [0.7, "#8e4577"],
    [0.88, "#e2785f"],
    [1, "#ffbe85"],
  ]);
  ctx.fillStyle = "#ffbe85";
  ctx.fillRect(0, horizon, width, height - horizon);

  for (let star = 0; star < 110; star++) {
    ctx.fillStyle = `rgba(255, 244, 236, ${0.08 + next() * 0.5})`;
    ctx.beginPath();
    ctx.arc(next() * width, next() * next() * horizon * 0.55, (0.5 + next() * 1.1) * u, 0, Math.PI * 2);
    ctx.fill();
  }

  const sunX = width * (tall ? 0.66 : 0.72);
  const sunY = horizon - 78 * u;
  glow(ctx, sunX, sunY, 560 * u, "255, 176, 122", 0.6);
  const disc = ctx.createLinearGradient(0, sunY - 76 * u, 0, sunY + 76 * u);
  disc.addColorStop(0, "#fff4dc");
  disc.addColorStop(1, "#ffab74");
  ctx.fillStyle = disc;
  ctx.beginPath();
  ctx.arc(sunX, sunY, 76 * u, 0, Math.PI * 2);
  ctx.fill();

  const step = Math.max(1, 3 * u);
  for (const layer of LAYERS) {
    const base = horizon + (height - horizon) * layer.rise + layer.height * u * 0.4;
    const spacing = layer.spacing * u;
    const phase = next() * Math.PI * 2;
    // Sharp crests and soft hollows: 1 - |sin| has that shape.
    const sharp = (x: number) =>
      1 - Math.abs(Math.sin((x / spacing) * Math.PI + phase + Math.sin((x / spacing) * 1.7 + phase) * 0.55));
    const ridge = (x: number) => {
      const swell = Math.sin((x / (spacing * 2.3)) * Math.PI * 2 + phase) * 0.4;
      return base - layer.height * u * (sharp(x) ** 1.35 + swell);
    };

    const outline = new Path2D();
    outline.moveTo(0, ridge(0));
    for (let x = step; x < width + step; x += step) outline.lineTo(x, ridge(x));

    const body = new Path2D(outline);
    body.lineTo(width + step, height);
    body.lineTo(0, height);
    body.closePath();
    const fill = ctx.createLinearGradient(0, base - layer.height * u * 1.4, 0, base + 240 * u);
    fill.addColorStop(0, layer.top);
    fill.addColorStop(1, layer.bottom);
    ctx.fillStyle = fill;
    ctx.fill(body);

    // The face of each crest turned away from the sun is in shadow.
    ctx.save();
    ctx.clip(body);
    for (let x = step; x < width; x += step) {
      if (!(sharp(x) > 0.9 && ridge(x) <= ridge(x - step) && ridge(x) < ridge(x + step))) continue;
      const side = x < sunX ? -1 : 1;
      const peak = ridge(x);
      const far = x + side * spacing * 0.46;
      const shade = ctx.createLinearGradient(x, peak, x + side * spacing * 0.2, peak + layer.height * u * 2);
      shade.addColorStop(0, "rgba(38, 8, 44, 0.34)");
      shade.addColorStop(1, "rgba(38, 8, 44, 0)");
      ctx.fillStyle = shade;
      ctx.beginPath();
      ctx.moveTo(x, peak);
      for (let part = 1; part <= 24; part++) {
        const along = x + ((far - x) * part) / 24;
        ctx.lineTo(along, ridge(along));
      }
      ctx.bezierCurveTo(
        x + side * spacing * 0.3,
        peak + layer.height * u * 1.5,
        x + side * spacing * 0.02,
        peak + layer.height * u * 1.1,
        x,
        peak,
      );
      ctx.fill();
    }
    ctx.restore();

    ctx.strokeStyle = `rgba(255, 196, 160, ${layer.rim})`;
    ctx.lineWidth = Math.max(0.75, 1.8 * u);
    ctx.stroke(outline);
  }

  grain(ctx, width, height, 0.03);
}
