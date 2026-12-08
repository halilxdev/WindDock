// A mountain by a lake, in the light of the time of day: the sun crosses the sky, then the moon,
// the stars, and the lamps of a few cabins on the shore.
import { glow, grain, noise, random, unit, type Ctx } from "../paint";

type Rgb = [number, number, number];

/** The sky and the land over a day (`at` in hours); in between, the colours blend. */
const HOURS: { at: number; top: Rgb; middle: Rgb; low: Rgb; land: Rgb; light: number }[] = [
  { at: 0, top: [4, 6, 18], middle: [10, 17, 42], low: [28, 40, 74], land: [9, 13, 28], light: 0 },
  { at: 5, top: [12, 15, 42], middle: [34, 36, 80], low: [86, 66, 110], land: [19, 19, 43], light: 0.1 },
  { at: 7, top: [60, 74, 138], middle: [188, 130, 156], low: [255, 186, 132], land: [66, 52, 90], light: 0.55 },
  { at: 9, top: [62, 128, 204], middle: [128, 182, 232], low: [214, 234, 244], land: [56, 88, 114], light: 0.9 },
  { at: 13, top: [38, 112, 202], middle: [98, 166, 232], low: [192, 224, 246], land: [46, 86, 110], light: 1 },
  { at: 17, top: [58, 108, 182], middle: [146, 176, 214], low: [248, 214, 160], land: [68, 78, 100], light: 0.85 },
  { at: 19, top: [50, 40, 104], middle: [164, 80, 132], low: [255, 132, 92], land: [64, 34, 72], light: 0.5 },
  { at: 20.5, top: [22, 22, 68], middle: [56, 40, 96], low: [138, 72, 116], land: [29, 19, 48], light: 0.16 },
  { at: 22, top: [6, 9, 27], middle: [14, 21, 52], low: [33, 42, 82], land: [10, 14, 31], light: 0.02 },
  { at: 24, top: [4, 6, 18], middle: [10, 17, 42], low: [28, 40, 74], land: [9, 13, 28], light: 0 },
];

/** The sun is up from `RISE` to `SET`, the moon the rest of the time (hours). */
const RISE = 6;
const SET = 20;

const mix = (a: Rgb, b: Rgb, t: number) => a.map((value, index) => value + (b[index] - value) * t) as Rgb;
const css = (color: Rgb, alpha = 1) => `rgba(${color.map(Math.round).join(", ")}, ${alpha})`;
const WHITE: Rgb = [255, 255, 255];

function sky(hour: number) {
  const next = HOURS.findIndex((entry) => entry.at > hour);
  const [from, to] = [HOURS[next - 1], HOURS[next]];
  const t = (hour - from.at) / (to.at - from.at);
  return {
    top: mix(from.top, to.top, t),
    middle: mix(from.middle, to.middle, t),
    low: mix(from.low, to.low, t),
    land: mix(from.land, to.land, t),
    light: from.light + (to.light - from.light) * t,
  };
}

/** `minutes` since midnight. */
export function daylight(ctx: Ctx, width: number, height: number, minutes: number) {
  const hour = (((minutes / 60) % 24) + 24) % 24;
  const { top, middle, low, land, light } = sky(hour);
  const u = unit(width, height);
  const tall = height > width;
  const next = random(71);
  const horizon = Math.round(height * (tall ? 0.68 : 0.66));

  const air = ctx.createLinearGradient(0, 0, 0, horizon);
  air.addColorStop(0, css(top));
  air.addColorStop(0.58, css(middle));
  air.addColorStop(1, css(low));
  ctx.fillStyle = air;
  ctx.fillRect(0, 0, width, horizon);

  const night = Math.max(0, 1 - light * 4);
  if (night > 0) {
    const stars = Math.round(((width / u) * (horizon / u)) / 3000);
    for (let star = 0; star < stars; star++) {
      const bright = next() > 0.97;
      ctx.fillStyle = css([226, 236, 255], night * (bright ? 0.95 : 0.12 + next() * 0.5));
      ctx.beginPath();
      ctx.arc(next() * width, next() * horizon * 0.92, (bright ? 1.7 : 0.5 + next() * 0.8) * u, 0, Math.PI * 2);
      ctx.fill();
    }
  }

  // The sun or the moon, on its arc from the left to the right. It stays left of the great peak
  // and above the far range, so that mornings and evenings do not hide it.
  const sunUp = hour >= RISE && hour < SET;
  const along = sunUp ? (hour - RISE) / (SET - RISE) : ((hour - SET + 24) % 24) / (24 - SET + RISE);
  const bodyX = width * (0.1 + 0.46 * along);
  const lowest = 150 * u;
  const bodyY = horizon - lowest - Math.sin(along * Math.PI) * (horizon * (tall ? 0.56 : 0.7) - lowest);
  // Low on the horizon the sun turns warm.
  const high = Math.min(1, Math.sin(along * Math.PI) * 1.8);
  const sun = mix([255, 150, 92], [255, 247, 222], high);
  if (sunUp) {
    glow(ctx, bodyX, bodyY, 560 * u, sun.map(Math.round).join(", "), 0.55 - high * 0.2);
    ctx.fillStyle = css(mix(sun, WHITE, 0.35));
    ctx.beginPath();
    ctx.arc(bodyX, bodyY, 46 * u, 0, Math.PI * 2);
    ctx.fill();
  } else {
    glow(ctx, bodyX, bodyY, 300 * u, "176, 196, 255", 0.2);
    const [moon, draw] = [document.createElement("canvas"), 36 * u];
    moon.width = moon.height = Math.ceil(draw * 2 + 2);
    const crescent = moon.getContext("2d");
    if (crescent) {
      crescent.fillStyle = "#eef2ff";
      crescent.beginPath();
      crescent.arc(draw + 1, draw + 1, draw, 0, Math.PI * 2);
      crescent.fill();
      // The part in shadow, bitten off the disc.
      crescent.globalCompositeOperation = "destination-out";
      crescent.beginPath();
      crescent.arc(draw * 1.55, draw * 0.72, draw * 0.92, 0, Math.PI * 2);
      crescent.fill();
      ctx.drawImage(moon, bodyX - draw, bodyY - draw);
    }
  }

  // A few long clouds, tinted by the horizon.
  for (let wisp = 0; wisp < 7; wisp++) {
    const x = next() * width;
    const y = horizon * (0.18 + next() * 0.55);
    const long = (180 + next() * 420) * u;
    ctx.save();
    ctx.translate(x, y);
    ctx.scale(1, 0.07 + next() * 0.05);
    glow(ctx, 0, 0, long, mix(low, WHITE, 0.25 + light * 0.45).map(Math.round).join(", "), 0.12 + light * 0.2);
    ctx.restore();
  }

  // The mountains: two ranges and one great peak with its snow.
  const peakX = width * (tall ? 0.62 : 0.68);
  const rise = (tall ? 520 : 420) * u;
  const spread = (tall ? 700 : 640) * u;
  const peak = new Path2D();
  peak.moveTo(peakX - spread, horizon);
  peak.bezierCurveTo(peakX - spread * 0.55, horizon - rise * 0.2, peakX - spread * 0.24, horizon - rise * 0.62, peakX - 34 * u, horizon - rise);
  peak.quadraticCurveTo(peakX, horizon - rise - 12 * u, peakX + 40 * u, horizon - rise * 0.98);
  peak.bezierCurveTo(peakX + spread * 0.26, horizon - rise * 0.6, peakX + spread * 0.56, horizon - rise * 0.2, peakX + spread, horizon);
  peak.closePath();

  const snowLine = horizon - rise * 0.66;
  const snow = new Path2D();
  snow.moveTo(peakX - spread, 0);
  snow.lineTo(peakX - spread, snowLine);
  const teeth = noise(83);
  const step = Math.max(2, 22 * u);
  for (let x = peakX - spread; x <= peakX + spread; x += step) {
    snow.lineTo(x, snowLine + (teeth(x / (46 * u), 3) - 0.5) * rise * 0.28);
  }
  snow.lineTo(peakX + spread, 0);
  snow.closePath();

  const range = (base: number, rough: number, seed: number) => {
    const shape = noise(seed);
    const path = new Path2D();
    path.moveTo(0, horizon);
    const fine = Math.max(1, 5 * u);
    for (let x = 0; x < width + fine; x += fine) {
      const at = x / (330 * u);
      const y = base - rough * u * (shape(at, 1) + 0.4 * shape(at * 2.9, 5) + 0.1 * shape(at * 11, 9));
      path.lineTo(x, Math.min(y, horizon));
    }
    path.lineTo(width + fine, horizon);
    path.closePath();
    return path;
  };
  const far = range(horizon, 170, 17);
  const near = range(horizon + 40 * u, 105, 29);

  const land3 = mix(low, land, 0.42);
  const mountains = () => {
    ctx.fillStyle = css(land3);
    ctx.fill(far);
    const face = ctx.createLinearGradient(0, horizon - rise, 0, horizon);
    face.addColorStop(0, css(mix(land, low, 0.18)));
    face.addColorStop(1, css(mix(land, low, 0.5)));
    ctx.fillStyle = face;
    ctx.fill(peak);
    ctx.save();
    ctx.clip(peak);
    // The snow takes the colour of the evening, and dims at night.
    const white = mix(mix(land, WHITE, 0.3), mix(WHITE, low, 0.3), Math.min(1, light * 1.5));
    ctx.fillStyle = css(white);
    ctx.fill(snow);
    // The side away from the light, behind the ridge that comes down from the summit.
    ctx.fillStyle = css(land, 0.26);
    ctx.beginPath();
    ctx.moveTo(peakX + 6 * u, horizon - rise - 20 * u);
    for (const [x, y] of [
      [-12, 0.82],
      [20, 0.66],
      [2, 0.5],
      [46, 0.34],
      [30, 0.18],
      [74, 0],
    ]) {
      ctx.lineTo(peakX + x * u, horizon - rise * y);
    }
    ctx.lineTo(peakX + spread, horizon);
    ctx.fill();
    ctx.restore();
    ctx.fillStyle = css(mix(low, land, 0.78));
    ctx.fill(near);
  };
  mountains();

  // The lake: the sky again, darker, with the mountains upside down in it.
  const water = ctx.createLinearGradient(0, horizon, 0, height);
  water.addColorStop(0, css(mix(low, land, 0.18)));
  water.addColorStop(0.4, css(mix(middle, land, 0.45)));
  water.addColorStop(1, css(mix(top, land, 0.6)));
  ctx.fillStyle = water;
  ctx.fillRect(0, horizon, width, height - horizon);
  ctx.save();
  ctx.beginPath();
  ctx.rect(0, horizon, width, height - horizon);
  ctx.clip();
  ctx.translate(0, horizon * 1.72);
  ctx.scale(1, -0.72);
  ctx.globalAlpha = 0.42;
  mountains();
  ctx.restore();

  // Ripples, finer far away.
  for (let ripple = 0; ripple < 420; ripple++) {
    const depth = next() ** 1.7;
    const y = horizon + depth * (height - horizon);
    ctx.fillStyle = css(next() > 0.5 ? mix(low, WHITE, 0.2) : land, 0.05 + next() * 0.13);
    ctx.fillRect(next() * width, y, (20 + next() * 120) * u * (0.4 + depth), (0.8 + depth * 2) * u);
  }
  // The path of light on the water.
  const shine = sunUp ? mix(sun, WHITE, 0.2) : ([196, 212, 255] as Rgb);
  const lowness = sunUp ? 1 - high * 0.65 : 0.45;
  for (let glint = 0; glint < 260; glint++) {
    const depth = next();
    const y = horizon + depth * (height - horizon) * 0.9;
    const wide = (30 + depth * 190) * u;
    ctx.fillStyle = css(shine, lowness * (0.12 + next() * 0.4) * (1 - depth * 0.65));
    ctx.fillRect(bodyX + (next() + next() - 1) * wide, y, (6 + next() * 34) * u, Math.max(1, 1.8 * u));
  }

  // The far shore, its pines, and at night the cabins.
  const shore = mix(land, [0, 0, 0], 0.35);
  const clumps = noise(97);
  ctx.fillStyle = css(shore);
  ctx.beginPath();
  ctx.moveTo(0, horizon + 2 * u);
  for (let x = 0; x < width + 12 * u; x += 12 * u) {
    ctx.lineTo(x, horizon - 7 * u * clumps(x / (110 * u), 2));
  }
  ctx.lineTo(width + 12 * u, horizon + 2 * u);
  ctx.fill();
  for (let x = 0; x < width; x += 9 * u) {
    const thick = clumps(x / (150 * u), 7);
    if (thick < 0.47) continue;
    const tree = (8 + next() * 26 * thick) * u;
    ctx.beginPath();
    ctx.moveTo(x, horizon - tree);
    ctx.lineTo(x + tree * 0.26, horizon + 2 * u);
    ctx.lineTo(x - tree * 0.26, horizon + 2 * u);
    ctx.fill();
  }
  const evening = Math.max(0, 1 - light * 2.2);
  if (evening > 0) {
    for (const [place, size] of [
      [0.56, 1],
      [0.585, 0.7],
      [0.79, 0.85],
      [0.9, 0.6],
    ]) {
      const x = width * place;
      glow(ctx, x, horizon - 7 * u, 34 * u * size, "255, 186, 92", 0.65 * evening);
      ctx.fillStyle = css([255, 216, 140], evening);
      ctx.fillRect(x - 3 * u * size, horizon - 10 * u * size, 6 * u * size, 5 * u * size);
      for (let streak = 1; streak < 9; streak++) {
        ctx.fillStyle = css([255, 186, 92], (evening * 0.5 * size) / streak ** 0.6);
        ctx.fillRect(x - (3 + next() * 5) * u, horizon + streak * 11 * u, (6 + next() * 10) * u, 2.2 * u);
      }
    }
  }

  grain(ctx, width, height, 0.025);
}
