/**
 * The colours of the adaptive looks: from a picture (the two hues that stand out and its overall
 * shade), or from the time of day. Pure functions, no DOM.
 */

/** Hue in degrees (0 to 360), saturation and lightness from 0 to 1. */
export type Hsl = [number, number, number];

export interface Palette {
  /** The shade of the whole picture, for the tint of the glass. */
  base: Hsl;
  /** The hue that stands out most, and a second one apart from it. */
  first: Hsl;
  second: Hsl;
}

/** Slices of the colour wheel the pixels are sorted into. */
const SLICES = 24;
/** The second hue is at least this far from the first, in degrees. */
const APART = 60;

export function toHsl(red: number, green: number, blue: number): Hsl {
  const [r, g, b] = [red / 255, green / 255, blue / 255];
  const max = Math.max(r, g, b);
  const min = Math.min(r, g, b);
  const lightness = (max + min) / 2;
  const chroma = max - min;
  if (!chroma) return [0, 0, lightness];
  const hue = max === r ? (g - b) / chroma + (g < b ? 6 : 0) : max === g ? (b - r) / chroma + 2 : (r - g) / chroma + 4;
  return [hue * 60, chroma / (1 - Math.abs(2 * lightness - 1)), lightness];
}

const distance = (a: number, b: number) => {
  const raw = Math.abs(a - b) % 360;
  return Math.min(raw, 360 - raw);
};

const clamp = (value: number, min: number, max: number) => Math.min(Math.max(value, min), max);

/** `pixels` as a canvas gives them: red, green, blue, alpha, one after the other. */
export function paletteOf(pixels: ArrayLike<number>): Palette {
  const weight = new Array<number>(SLICES).fill(0);
  const saturation = new Array<number>(SLICES).fill(0);
  const hues = new Array<number>(SLICES).fill(0);
  const total = [0, 0, 0];
  let count = 0;
  for (let index = 0; index + 3 < pixels.length; index += 4) {
    if (pixels[index + 3] < 128) continue;
    const [r, g, b] = [pixels[index], pixels[index + 1], pixels[index + 2]];
    total[0] += r;
    total[1] += g;
    total[2] += b;
    count++;
    const [h, s, l] = toHsl(r, g, b);
    // Vivid, middle tones count; greys, near blacks and near whites hardly do.
    const vivid = s * (1 - Math.abs(2 * l - 1));
    const slice = Math.floor((h / 360) * SLICES) % SLICES;
    weight[slice] += vivid;
    saturation[slice] += s * vivid;
    hues[slice] += h * vivid;
  }
  const base = count ? toHsl(total[0] / count, total[1] / count, total[2] / count) : ([220, 0.1, 0.2] as Hsl);

  // A hue spread over two neighbour slices is not beaten by one gathered in a single slice.
  const around = weight.map((own, i) => own + (weight[(i + 1) % SLICES] + weight[(i + SLICES - 1) % SLICES]) / 2);
  const hueOf = (i: number): Hsl => [hues[i] / weight[i], saturation[i] / weight[i], 0.6];
  const ranked = around
    .map((score, i) => ({ score, i }))
    .filter(({ i }) => weight[i] > 0)
    .sort((a, b) => b.score - a.score);

  // A grey picture: quiet colours of its own shade.
  if (!ranked.length || weight.reduce((sum, one) => sum + one, 0) < count * 0.03) {
    return { base, first: [base[0] || 215, 0.35, 0.66], second: [(base[0] || 215) + 30, 0.3, 0.72] };
  }
  const first = hueOf(ranked[0].i);
  const other = ranked.find(
    ({ i, score }) => distance(hueOf(i)[0], first[0]) >= APART && score > ranked[0].score * 0.12,
  );
  const second: Hsl = other ? hueOf(other.i) : [(first[0] + 40) % 360, first[1], first[2]];
  return {
    base,
    first: [first[0], clamp(first[1], 0.65, 0.95), 0.62],
    second: [second[0], clamp(second[1], 0.6, 0.95), 0.66],
  };
}

const css = ([h, s, l]: Hsl, alpha = 1) =>
  `hsl(${Math.round(h)} ${Math.round(s * 100)}% ${Math.round(l * 100)}% / ${alpha})`;

/** `r g b` of a colour, the form `--light-rgb` takes. */
function triplet([h, s, l]: Hsl): string {
  const a = s * Math.min(l, 1 - l);
  const channel = (n: number) => {
    const k = (n + h / 30) % 12;
    return Math.round(255 * (l - a * Math.max(-1, Math.min(k - 3, 9 - k, 1))));
  };
  return `${channel(0)} ${channel(8)} ${channel(4)}`;
}

/** The colours of a day: hour, then the hues of the tint and of the two accents. */
const DAY: [hour: number, base: number, first: number, second: number][] = [
  [0, 232, 230, 268], // night
  [5, 255, 272, 322], // before dawn
  [7, 335, 344, 28], // dawn
  [10, 205, 200, 165], // morning
  [13, 214, 210, 45], // noon
  [17, 28, 38, 12], // golden hour
  [19.5, 320, 12, 305], // sunset
  [21.5, 255, 262, 214], // dusk
  [24, 232, 230, 268],
];

/** From one hue to another by the short way round the wheel. */
const between = (from: number, to: number, share: number) => {
  const turn = ((((to - from) % 360) + 540) % 360) - 180;
  return from + turn * share;
};

/** The palette of a time of day, for the "Horizon" look. */
export function daylight(minutes: number): Palette {
  const hour = (minutes / 60) % 24;
  const next = DAY.findIndex(([at]) => at > hour);
  const [start, end] = [DAY[next - 1], DAY[next]];
  const share = (hour - start[0]) / (end[0] - start[0]);
  const hue = (index: 1 | 2 | 3) => (between(start[index], end[index], share) + 360) % 360;
  return { base: [hue(1), 0.42, 0.2], first: [hue(2), 0.85, 0.64], second: [hue(3), 0.8, 0.66] };
}

/** The variables of a dock drawn in these colours. */
export function lookOf({ base, first, second }: Palette): Record<string, string> {
  const tint: Hsl = [base[0], clamp(base[1], 0.12, 0.45), 0.14];
  const ink: Hsl = [first[0], 0.5, 0.1];
  return {
    "--bar-tint": css(tint),
    "--bar-ring": `linear-gradient(115deg, ${css(first, 0.85)}, rgb(255 255 255 / 0.1) 38%, rgb(255 255 255 / 0.06) 62%, ${css(second, 0.8)})`,
    "--bar-sheen": `linear-gradient(100deg, ${css(first, 0.2)}, transparent 42%, transparent 58%, ${css(second, 0.2)})`,
    "--start-plate": `linear-gradient(150deg, ${css(first)}, ${css(second)})`,
    "--start-plate-color": css(ink),
    "--start-plate-shadow": `0 6px 16px -6px ${css(first, 0.85)}`,
    "--media-primary-bg": css(first),
    "--media-primary-color": css(ink),
    "--indicator-active-fill": `linear-gradient(90deg, ${css(first)}, ${css(second)})`,
    "--separator-color": css(first, 0.38),
    "--light-rgb": triplet(first),
    "--clock-glow": css(first, 0.36),
    "--meter-processor": css(first),
    "--meter-memory": css(second),
    "--timer-color": css(first),
    // One accent everywhere, the popups and the Start screen included.
    "--accent": css(first),
    "--accent-fill": css(first),
    "--accent-soft": css(first, 0.28),
    "--on-accent": css(ink),
    "--focus-ring": `0 0 0 2px ${css(first, 0.6)}`,
    "--popup-tint": css(tint),
    "--start-overlay": css([base[0], tint[1], 0.08], 0.38),
  };
}
