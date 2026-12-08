// A polar night: stars, two curtains of light, and a dark skyline with pines.
import { canvas, glow, grain, noise, random, unit, vertical, type Ctx } from "../paint";

/** Colours as `r, g, b`; heights and swings are shares of the picture. */
const CURTAINS = [
  { y: 0.62, swing: 0.055, reach: 0.48, light: "74, 255, 172", high: "128, 92, 255", strength: 1, phase: 0.8 },
  { y: 0.4, swing: 0.07, reach: 0.28, light: "44, 212, 224", high: "96, 74, 232", strength: 0.5, phase: 3.4 },
];

export function aurora(ctx: Ctx, width: number, height: number) {
  const u = unit(width, height);
  const next = random(23);
  const wobble = noise(5);

  vertical(ctx, width, 0, height, [
    [0, "#02040c"],
    [0.55, "#061025"],
    [0.82, "#0a1a2e"],
    [1, "#08131f"],
  ]);

  const stars = Math.round(((width / u) * (height / u)) / 3200);
  for (let star = 0; star < stars; star++) {
    const x = next() * width;
    const y = next() * height * 0.85;
    const bright = next() > 0.975;
    ctx.fillStyle = `rgba(224, 236, 255, ${bright ? 0.95 : 0.12 + next() * 0.5})`;
    ctx.beginPath();
    ctx.arc(x, y, (bright ? 1.8 : 0.45 + next() * 0.8) * u, 0, Math.PI * 2);
    ctx.fill();
    if (bright) glow(ctx, x, y, 14 * u, "170, 205, 255", 0.35);
  }

  // The curtains are painted small and scaled up: soft edges come for free.
  const [layer, paint] = canvas(width / 5, height / 5);
  paint.globalCompositeOperation = "lighter";
  for (const curtain of CURTAINS) {
    for (let x = 0; x < layer.width; x++) {
      const across = x / layer.width;
      const bend = Math.sin(across * Math.PI * 1.8 + curtain.phase) + (wobble(across * 6, curtain.phase) - 0.5) * 1.1;
      const base = layer.height * (curtain.y + bend * curtain.swing);
      const rays = wobble(x * 0.16, curtain.phase * 7);
      const patch = wobble(across * 4, curtain.phase * 3);
      const strength = curtain.strength * (0.12 + 0.88 * patch) * (0.35 + 0.65 * rays);
      const reach = layer.height * curtain.reach * (0.45 + wobble(across * 11, curtain.phase * 5));
      const light = paint.createLinearGradient(0, base - reach, 0, base + reach * 0.07);
      light.addColorStop(0, `rgba(${curtain.high}, 0)`);
      light.addColorStop(0.5, `rgba(${curtain.high}, ${strength * 0.3})`);
      light.addColorStop(0.9, `rgba(${curtain.light}, ${strength * 0.78})`);
      light.addColorStop(1, `rgba(${curtain.light}, 0)`);
      paint.fillStyle = light;
      paint.fillRect(x, base - reach, 1, reach * 1.07);
    }
  }
  ctx.save();
  ctx.globalCompositeOperation = "screen";
  ctx.drawImage(layer, 0, 0, width, height);
  // A wider, dimmer copy: the halo around the curtains.
  ctx.globalAlpha = 0.5;
  ctx.filter = `blur(${44 * u}px)`;
  ctx.drawImage(layer, 0, 0, width, height);
  ctx.restore();

  const skyline = (base: number, rough: number, seed: number, color: string) => {
    const peaks = noise(seed);
    const at = (x: number) => {
      const along = x / (280 * u);
      return base - rough * u * (peaks(along, 1) + 0.45 * peaks(along * 2.7, 4) + 0.12 * peaks(along * 9, 8));
    };
    const step = Math.max(1, 4 * u);
    ctx.fillStyle = color;
    ctx.beginPath();
    ctx.moveTo(0, height);
    for (let x = 0; x < width + step; x += step) ctx.lineTo(x, at(x));
    ctx.lineTo(width + step, height);
    ctx.fill();
    return at;
  };
  // The snow field far away still catches some of the light.
  glow(ctx, width * 0.5, height * 0.88, width * 0.62, "56, 214, 160", 0.1);
  skyline(height * 0.915, 170, 31, "#0a1a29");
  const near = skyline(height * 0.985, 90, 47, "#03080e");

  // Pines along the near skyline, in clumps.
  const clumps = noise(61);
  for (let x = 0; x < width; x += 13 * u) {
    if (clumps(x / (170 * u), 2) < 0.52) continue;
    const tall = (22 + next() * 46) * u;
    const half = tall * 0.2;
    const foot = near(x) + 8 * u;
    ctx.beginPath();
    for (let tier = 0; tier < 3; tier++) {
      const top = foot - tall + (tier * tall) / 4;
      const spread = half * (0.55 + tier * 0.3);
      ctx.moveTo(x, top);
      ctx.lineTo(x + spread, top + tall * 0.5);
      ctx.lineTo(x - spread, top + tall * 0.5);
    }
    ctx.fill();
  }

  grain(ctx, width, height, 0.025);
}
