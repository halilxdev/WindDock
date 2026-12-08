// A wallpaper drawn at the size asked: for a thumbnail, or at the exact pixels of a monitor
// before it is given to Windows.
import { invoke } from "@tauri-apps/api/core";
import { BUILT_IN, cover, load, momentOf } from "./catalog";
import { canvas } from "./paint";

/** Quality of the JPEG given to Windows. */
const QUALITY = 0.94;

/** The picture of a source (`builtin:<id>` or `custom:<name>`), adapted to the size. `picture`
 *  is an imported image already at hand, else it is asked to the backend. `moment` is the time
 *  of day shown by a wallpaper that follows it. */
export async function draw(
  source: string,
  width: number,
  height: number,
  picture?: string,
  moment = momentOf(source),
) {
  const [element, ctx] = canvas(width, height);
  if (source.startsWith("custom:")) {
    const url = picture ?? (await invoke<string>("custom_wallpaper", { source }));
    cover(ctx, await load(url), element.width, element.height, [0.5, 0.5]);
  } else {
    const found = BUILT_IN.find((item) => source === `builtin:${item.id}`);
    if (!found) throw new Error(`unknown wallpaper ${source}`);
    await found.draw(ctx, element.width, element.height, moment);
  }
  return element;
}

const jpeg = (element: HTMLCanvasElement) =>
  new Promise<Blob>((done, failed) =>
    element.toBlob(
      (blob) => (blob ? done(blob) : failed(new Error("cannot encode the picture"))),
      "image/jpeg",
      QUALITY,
    ),
  );

/** Draws a wallpaper at the exact size of a monitor and makes it that monitor's. */
export async function applyWallpaper(
  source: string,
  monitor: { id: string; width: number; height: number },
  picture?: string,
) {
  const moment = momentOf(source);
  const element = await draw(source, monitor.width, monitor.height, picture, moment);
  const bytes = new Uint8Array(await (await jpeg(element)).arrayBuffer());
  // The bytes go as they are; where they go travels beside them.
  await invoke("apply_wallpaper", bytes, {
    headers: { monitor: monitor.id, source, moment: String(moment) },
  });
}
