// Turns the captures of the installer pictures into 24-bit bitmaps, as NSIS wants them.
// usage: node tools/installer/to-bmp.mjs <folder with the captures>
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { decode } from "../preview/png.mjs";

const source = process.argv[2];
if (!source) throw new Error("give the folder with installer-sidebar.png and installer-header.png");
const target = fileURLToPath(new URL("../../src-tauri/windows/", import.meta.url));

/** A bottom-up 24-bit BMP, rows padded to 4 bytes. */
function bitmap({ width, height, channels, pixels }) {
  const row = Math.ceil((width * 3) / 4) * 4;
  const file = Buffer.alloc(54 + row * height);
  file.write("BM", 0, "latin1");
  file.writeUInt32LE(file.length, 2);
  file.writeUInt32LE(54, 10);
  file.writeUInt32LE(40, 14);
  file.writeInt32LE(width, 18);
  file.writeInt32LE(height, 22);
  file.writeUInt16LE(1, 26);
  file.writeUInt16LE(24, 28);
  file.writeUInt32LE(row * height, 34);
  file.writeInt32LE(2835, 38);
  file.writeInt32LE(2835, 42);
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const from = (y * width + x) * channels;
      const to = 54 + (height - 1 - y) * row + x * 3;
      file[to] = pixels[from + 2];
      file[to + 1] = pixels[from + 1];
      file[to + 2] = pixels[from];
    }
  }
  return file;
}

for (const [name, width, height] of [["installer-sidebar", 164, 314], ["installer-header", 150, 57]]) {
  const image = decode(readFileSync(join(source, `${name}.png`)));
  if (image.width !== width || image.height !== height) throw new Error(`${name}: expected ${width}x${height}`);
  writeFileSync(join(target, `${name}.bmp`), bitmap(image));
  console.log(`${name}.bmp`);
}
