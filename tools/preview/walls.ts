// The built-in wallpapers drawn at the size of real screens, to judge them:
// walls.html, walls.html?one=<id>&w=2560&h=1440 for one of them at full size, or walls.html?day=1
// for the one that follows the time, hour by hour.
import { BUILT_IN } from "../../src/wallpapers/catalog";
import { currentMoment } from "../../src/wallpapers/moment";
import { draw } from "../../src/wallpapers/render";

const query = new URLSearchParams(location.search);
const one = query.get("one");

async function day() {
  const grid = document.createElement("div");
  grid.className = "day";
  document.body.append(grid);
  for (const hour of [0, 5.5, 7, 9, 13, 17, 19, 20.5]) {
    const moment = currentMoment(new Date(2026, 2, 12, Math.floor(hour), (hour % 1) * 60));
    const tile = document.createElement("figure");
    const label = document.createElement("figcaption");
    label.textContent = `${hour}h`;
    tile.append(await draw("builtin:daylight", 1920, 1080, undefined, moment), label);
    grid.append(tile);
  }
}

async function main() {
  if (query.has("day")) {
    await day();
  } else if (one) {
    const picture = await draw(`builtin:${one}`, Number(query.get("w") ?? 2560), Number(query.get("h") ?? 1440));
    picture.className = "full";
    document.body.append(picture);
  } else {
    for (const { id } of BUILT_IN) {
      const row = document.createElement("div");
      row.className = "row";
      const times: number[] = [];
      for (const [width, height] of [
        [2560, 1440],
        [1440, 2560],
      ]) {
        const start = performance.now();
        row.append(await draw(`builtin:${id}`, width, height));
        times.push(Math.round(performance.now() - start));
      }
      const label = document.createElement("span");
      label.textContent = `${id}: ${times.join(" / ")} ms`;
      row.append(label);
      document.body.append(row);
    }
  }
  (window as unknown as { __ready: boolean }).__ready = true;
}

void main();
