// The pictures of the NSIS installer, at their exact pixel sizes:
// installer.html?part=sidebar (164x314) or ?part=header (150x57).
// `node tools/installer/to-bmp.mjs` turns the captures into the bitmaps of src-tauri/windows.
import icon from "../../src-tauri/icons/source/icon.svg?raw";

const part = new URLSearchParams(location.search).get("part") ?? "sidebar";

const logo = (size: number) => icon.replace('width="1024" height="1024"', `width="${size}" height="${size}"`);

/** A monitor with its own dock (fewer apps on the narrow one): what WindDock is about. */
function monitor(x: number, y: number, width: number, height: number, apps: number) {
  const dock = apps * 7 + 10;
  const left = x + (width - dock) / 2;
  const top = y + height - 10;
  const square = (at: number, color: string, opacity: number) =>
    `<rect x="${left + at}" y="${top + 1.5}" width="4" height="4" rx="1.2" fill="${color}" fill-opacity="${opacity}"/>`;
  const others = Array.from({ length: apps }, (_, index) => square(10 + index * 7, "#fff", 0.85 - index * 0.25));
  return `<rect x="${x}" y="${y}" width="${width}" height="${height}" rx="5" fill="url(#screen)" stroke="#fff" stroke-opacity=".28"/>
    <rect x="${left}" y="${top}" width="${dock}" height="7" rx="3" fill="#0d0e13" fill-opacity=".78"/>
    ${square(3, "#4f86ff", 1)}${others.join("")}`;
}

if (part === "sidebar") {
  document.body.innerHTML = `<div style="position:relative;width:164px;height:314px;overflow:hidden;
      background:radial-gradient(130% 55% at 50% 24%, #313a63, transparent 70%), linear-gradient(175deg, #1b1e36, #2a2140 52%, #101116);">
    <div style="position:absolute;left:44px;top:52px;filter:drop-shadow(0 10px 18px rgb(0 0 0 / .5))">${logo(76)}</div>
    <div style="position:absolute;top:140px;width:100%;text-align:center;color:#fff;font-size:22px;font-weight:600">WindDock</div>
    <svg style="position:absolute;left:0;top:214px" width="164" height="70" viewBox="0 0 164 70">
      <defs><linearGradient id="screen" x1="0" y1="0" x2="1" y2="1"><stop stop-color="#6c93bd"/><stop offset=".55" stop-color="#434f7c"/><stop offset="1" stop-color="#6e486c"/></linearGradient></defs>
      ${monitor(24, 12, 78, 46, 3)}${monitor(112, 2, 30, 56, 2)}
    </svg>
  </div>`;
} else {
  document.body.innerHTML = `<div style="display:flex;align-items:center;gap:8px;width:150px;height:57px;padding-left:10px;
      box-sizing:border-box;background:#fff;color:#1a1c23;font-size:17px;font-weight:600">
    ${logo(36)}<span>WindDock</span>
  </div>`;
}

(window as unknown as { __ready: boolean }).__ready = true;
