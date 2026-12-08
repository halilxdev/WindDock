// The built-in wallpapers drawn at the size of real screens, to judge them:
// walls.html, or walls.html?one=<id>&w=2560&h=1440 for one of them at full size.
import { BUILT_IN } from "../../src/wallpapers/catalog";
import { draw } from "../../src/wallpapers/render";

const query = new URLSearchParams(location.search);
const one = query.get("one");

async function main() {
  if (one) {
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
