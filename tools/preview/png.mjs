// Just enough PNG for the preview tools, without a dependency: reading what the browser writes
// (8-bit RGB or RGBA, not interlaced) and writing an animated PNG (APNG).
import { crc32, deflateSync, inflateSync } from "node:zlib";

/** { width, height, channels, pixels } of a PNG. */
export function decode(png) {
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
      const predicted = [0, left, up, (left + up) >> 1, paeth(left, up, corner)][filter];
      pixels[y * stride + x] = (raw[y * (stride + 1) + 1 + x] + predicted) & 255;
    }
  }
  return { width, height, channels, pixels };
}

function paeth(left, up, corner) {
  const p = left + up - corner;
  const [a, b, c] = [Math.abs(p - left), Math.abs(p - up), Math.abs(p - corner)];
  return a <= b && a <= c ? left : b <= c ? up : corner;
}

function chunk(type, body) {
  const out = Buffer.alloc(12 + body.length);
  out.writeUInt32BE(body.length, 0);
  out.write(type, 4, "latin1");
  body.copy(out, 8);
  out.writeUInt32BE(crc32(out.subarray(4, 8 + body.length)), 8 + body.length);
  return out;
}

/** RGBA pixels as compressed scanlines, each with the filter that suits it. */
function scanlines(rgba, width, height) {
  const row = width * 4;
  const out = Buffer.alloc((row + 1) * height);
  let previous = Buffer.alloc(row);
  for (let y = 0; y < height; y++) {
    const current = rgba.subarray(y * row, (y + 1) * row);
    let best = null;
    for (let filter = 0; filter < 5; filter++) {
      const filtered = Buffer.alloc(row);
      let cost = 0;
      for (let i = 0; i < row; i++) {
        const left = i >= 4 ? current[i - 4] : 0;
        const up = previous[i];
        const corner = i >= 4 ? previous[i - 4] : 0;
        const predicted = [0, left, up, (left + up) >> 1, paeth(left, up, corner)][filter];
        filtered[i] = (current[i] - predicted) & 255;
        cost += filtered[i] < 128 ? filtered[i] : 256 - filtered[i];
      }
      if (!best || cost < best.cost) best = { filter, filtered, cost };
    }
    out[y * (row + 1)] = best.filter;
    best.filtered.copy(out, y * (row + 1) + 1);
    previous = current;
  }
  return deflateSync(out, { level: 9 });
}

/** A change of one channel this small cannot be seen (the dithering of a moving gradient). */
const UNSEEN = 3;

/**
 * What `image` changes on `canvas` (RGBA), which it updates: the smallest rectangle holding it,
 * with every other pixel of it transparent. Null if nothing visible changes.
 */
function difference(canvas, image) {
  const { width, height, channels, pixels } = image;
  const changes = Buffer.alloc(width * height * 4);
  let [left, top, right, bottom] = [width, height, -1, -1];
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const from = (y * width + x) * channels;
      const at = (y * width + x) * 4;
      if ([0, 1, 2].every((c) => Math.abs(pixels[from + c] - canvas[at + c]) <= UNSEEN)) continue;
      for (let c = 0; c < 3; c++) canvas[at + c] = changes[at + c] = pixels[from + c];
      canvas[at + 3] = changes[at + 3] = 255;
      [left, top, right, bottom] = [Math.min(left, x), Math.min(top, y), Math.max(right, x), y];
    }
  }
  if (right < 0) return null;
  const area = { x: left, y: top, w: right - left + 1, h: bottom - top + 1 };
  const cut = Buffer.alloc(area.w * area.h * 4);
  for (let y = 0; y < area.h; y++) {
    const start = ((area.y + y) * width + area.x) * 4;
    changes.copy(cut, y * area.w * 4, start, start + area.w * 4);
  }
  return { area, data: cut };
}

/**
 * An animated PNG that loops, from PNG frames of one size shown `delay` ms each. After the first,
 * each frame stores only what changed; one that changes nothing just lasts longer.
 */
export function animate(frames, delay) {
  const images = frames.map(decode);
  const { width, height } = images[0];
  // Opaque black, then the first frame draws everything.
  const canvas = Buffer.alloc(width * height * 4);
  const parts = [];
  images.forEach((image, index) => {
    if (index === 0) {
      for (let pixel = 0; pixel < width * height; pixel++) {
        image.pixels.copy(canvas, pixel * 4, pixel * image.channels, pixel * image.channels + 3);
        canvas[pixel * 4 + 3] = 255;
      }
      parts.push({ area: { x: 0, y: 0, w: width, h: height }, data: Buffer.from(canvas), delay });
      return;
    }
    const part = difference(canvas, image);
    if (part) parts.push({ ...part, delay });
    else parts[parts.length - 1].delay += delay;
  });

  const header = Buffer.alloc(13);
  header.writeUInt32BE(width, 0);
  header.writeUInt32BE(height, 4);
  header.set([8, 6, 0, 0, 0], 8);
  const animation = Buffer.alloc(8);
  animation.writeUInt32BE(parts.length, 0);
  const out = [Buffer.from("\x89PNG\r\n\x1a\n", "latin1"), chunk("IHDR", header), chunk("acTL", animation)];

  let sequence = 0;
  parts.forEach(({ area, data, delay: lasts }, index) => {
    const control = Buffer.alloc(26);
    control.writeUInt32BE(sequence++, 0);
    control.writeUInt32BE(area.w, 4);
    control.writeUInt32BE(area.h, 8);
    control.writeUInt32BE(area.x, 12);
    control.writeUInt32BE(area.y, 16);
    control.writeUInt16BE(lasts, 20);
    control.writeUInt16BE(1000, 22);
    // dispose_op 0: leave it; blend_op 1: transparent pixels keep what was there.
    control[25] = index === 0 ? 0 : 1;
    out.push(chunk("fcTL", control));
    const lines = scanlines(data, area.w, area.h);
    if (index === 0) out.push(chunk("IDAT", lines));
    else {
      const numbered = Buffer.alloc(4 + lines.length);
      numbered.writeUInt32BE(sequence++, 0);
      lines.copy(numbered, 4);
      out.push(chunk("fdAT", numbered));
    }
  });
  out.push(chunk("IEND", Buffer.alloc(0)));
  return Buffer.concat(out);
}
