// The built-in wallpapers: the pictures dropped in `images/` (see its README) come first, then
// the scenes drawn by code. Each one fills a canvas of any size and shape.
import focus from "./focus.json";
import { currentMoment, minutesOf } from "./moment";
import type { Ctx } from "./paint";
import { aurora } from "./scenes/aurora";
import { bokeh } from "./scenes/bokeh";
import { contours } from "./scenes/contours";
import { daylight } from "./scenes/daylight";
import { dunes } from "./scenes/dunes";
import { glass } from "./scenes/glass";
import { scope } from "./scenes/scope";
import { shapes } from "./scenes/shapes";

export interface BuiltIn {
  id: string;
  /** Follows the time of day: drawn again every quarter hour. */
  living?: boolean;
  /** `moment` (moment.ts) matters to a living one only. */
  draw: (ctx: Ctx, width: number, height: number, moment: number) => void | Promise<void>;
}

const SCENES: BuiltIn[] = [
  { id: "daylight", living: true, draw: (ctx, width, height, moment) => daylight(ctx, width, height, minutesOf(moment)) },
  { id: "contours", draw: contours },
  { id: "dunes", draw: dunes },
  { id: "aurora", draw: aurora },
  { id: "glass", draw: glass },
  { id: "bokeh", draw: bokeh },
  { id: "shapes", draw: shapes },
  { id: "scope", draw: scope },
];

/** `images/<name>.<ext>`, with an optional upright version `images/<name>.portrait.<ext>`. */
const files = import.meta.glob("./images/*.{jpg,jpeg,png,webp,JPG,JPEG,PNG,WEBP}", {
  eager: true,
  query: "?url",
  import: "default",
}) as Record<string, string>;

/** The identifier of a file name: lower case letters, digits and hyphens (as the backend wants). */
const identifier = (name: string) =>
  name
    .normalize("NFD")
    .replace(/[̀-ͯ]/g, "")
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+|-+$/g, "")
    .slice(0, 64);

export function load(url: string): Promise<HTMLImageElement> {
  const image = new Image();
  image.src = url;
  return image.decode().then(() => image);
}

/** Fills the canvas with a picture without distorting it: it is cropped around `focus`, a
 *  point of the picture in shares of its width and height. */
export function cover(ctx: Ctx, image: HTMLImageElement, width: number, height: number, [atX, atY]: number[]) {
  const scale = Math.max(width / image.naturalWidth, height / image.naturalHeight);
  const [cropWidth, cropHeight] = [width / scale, height / scale];
  const within = (value: number, most: number) => Math.min(Math.max(value, 0), most);
  const x = within(atX * image.naturalWidth - cropWidth / 2, image.naturalWidth - cropWidth);
  const y = within(atY * image.naturalHeight - cropHeight / 2, image.naturalHeight - cropHeight);
  ctx.drawImage(image, x, y, cropWidth, cropHeight, 0, 0, width, height);
}

const pictures = new Map<string, { wide?: string; tall?: string }>();
for (const [path, url] of Object.entries(files).sort()) {
  const name = path.slice(path.lastIndexOf("/") + 1).replace(/\.[^.]+$/, "");
  const upright = /\.portrait$/i.test(name);
  const id = identifier(name.replace(/\.portrait$/i, ""));
  if (id) pictures.set(id, { ...pictures.get(id), [upright ? "tall" : "wide"]: url });
}

const PICTURES: BuiltIn[] = [...pictures].map(([id, { wide, tall }]) => ({
  id,
  draw: async (ctx, width, height) => {
    // The version of the right orientation, or the other one cropped.
    const url = (height > width ? (tall ?? wide) : (wide ?? tall)) as string;
    const point = (focus as Record<string, number[]>)[id] ?? [0.5, 0.5];
    cover(ctx, await load(url), width, height, point);
  },
}));

export const BUILT_IN: BuiltIn[] = [...PICTURES, ...SCENES.filter((scene) => !pictures.has(scene.id))];

/** The moment a source shows if drawn now: 0 for a still one. */
export const momentOf = (source: string) =>
  BUILT_IN.some((item) => item.living && source === `builtin:${item.id}`) ? currentMoment() : 0;
