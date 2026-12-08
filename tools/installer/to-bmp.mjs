// Turns the captures of the installer pictures into 24-bit bitmaps, as NSIS wants them.
// usage: node tools/installer/to-bmp.mjs <folder with the captures>
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { inflateSync } from "node:zlib";

const source = process.argv[2];
if (!source) throw new Error("give the folder with installer-sidebar.png and installer-header.png");
const target = fileURLToPath(new URL("../../src-tauri/windows/", import.meta.url));

/** Pixels of an 8-bit RGB or RGBA PNG (not interlaced), as the browser writes them. */
function decode(png) {
  let at = 8;
  let width = 0;
  let height = 0;
  let channels = 0;
  const data = [];
  while (at < png.length) {
    const length = png.readUInt32BE(at);
    const type = png.toString("latin1", at + 4, at + 8);
    const body = png.subarray(at + 8, at + 8 + length);
    if (type === "IHDR") {
      width = body.readUInt32BE(0);
      height = body.readUInt32BE(4);
      channels = body[9] === 6 ? 4 : 3;
      if (body[8] !== 8 || (body[9] !== 6 && body[9] !== 2) || body[12] !== 0) throw new Error("unexpected PNG");
    }
    if (type === "IDAT") data.push(body);
    at += 12 + length;
  }
  const raw = inflateSync(Buffer.concat(data));
  const stride = width * channels;
  const pixels = Buffer.alloc(stride * height);
  for (let y = 0; y < height; y++) {
    const filter = raw[y * (stride + 1)];
    for (let x = 0; x < stride; x++) {
      const left = x >= channels ? pixels[y * stride + x - channels] : 0;
      const up = y ? pixels[(y - 1) * stride + x] : 0;
      const corner = y && x >= channels ? pixels[(y - 1) * stride + x - channels] : 0;
      const p = left + up - corner;
      const distance = [Math.abs(p - left), Math.abs(p - up), Math.abs(p - corner)];
      const paeth = distance[0] <= distance[1] && distance[0] <= distance[2] ? left : distance[1] <= distance[2] ? up : corner;
      const predicted = [0, left, up, (left + up) >> 1, paeth][filter];
      pixels[y * stride + x] = (raw[y * (stride + 1) + 1 + x] + predicted) & 255;
    }
  }
  return { width, height, channels, pixels };
}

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
