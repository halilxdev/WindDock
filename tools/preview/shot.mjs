// Screenshots of the preview in headless Edge (or Chrome), driven over the DevTools protocol.
// No dependency: Node 22+ has `fetch` and `WebSocket`.
//
//   node node_modules/vite/bin/vite.js build --config tools/preview/vite.config.mjs
//   node tools/preview/shot.mjs <output folder> [name prefix...]
import { spawn } from "node:child_process";
import { createServer } from "node:http";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { extname, join, normalize, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { animate } from "./png.mjs";
import { SHOTS } from "./shots.mjs";

const [output, ...wanted] = process.argv.slice(2);
if (!output) throw new Error("usage: node tools/preview/shot.mjs <output folder> [name prefix...]");
const shots = wanted.length ? SHOTS.filter((shot) => wanted.some((prefix) => shot.name.startsWith(prefix))) : SHOTS;

const root = fileURLToPath(new URL("../../node_modules/.cache/winddock-preview", import.meta.url));
const types = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".svg": "image/svg+xml" };
const server = createServer((request, response) => {
  const path = decodeURIComponent(new URL(request.url, "http://localhost").pathname);
  const file = join(root, normalize(path).replace(/^[/\\.]+/, "") || "index.html");
  if (!file.startsWith(resolve(root)) || !existsSync(file)) return void response.writeHead(404).end();
  response.writeHead(200, { "content-type": types[extname(file)] ?? "application/octet-stream" });
  response.end(readFileSync(file));
});
await new Promise((done) => server.listen(0, "127.0.0.1", done));
const base = `http://127.0.0.1:${server.address().port}`;

const browserPath =
  process.env.BROWSER_PATH ??
  [
    "C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe",
    "C:\\Program Files\\Microsoft\\Edge\\Application\\msedge.exe",
    "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe",
  ].find(existsSync);
const profile = mkdtempSync(join(tmpdir(), "winddock-shot-"));
const browser = spawn(
  browserPath,
  [
    "--headless=new",
    "--remote-debugging-port=0",
    `--user-data-dir=${profile}`,
    "--no-first-run",
    "--no-default-browser-check",
    "--hide-scrollbars",
    "--force-color-profile=srgb",
    "about:blank",
  ],
  { stdio: "ignore" },
);

const sleep = (ms) => new Promise((done) => setTimeout(done, ms));

async function until(check, label, timeout = 20000) {
  const end = Date.now() + timeout;
  while (Date.now() < end) {
    const value = await check().catch(() => null);
    if (value) return value;
    await sleep(100);
  }
  throw new Error(`timed out: ${label}`);
}

const port = await until(async () => readFileSync(join(profile, "DevToolsActivePort"), "utf8").split("\n")[0], "browser");
const page = await until(async () => {
  const list = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
  return list.find((target) => target.type === "page");
}, "page");

const socket = new WebSocket(page.webSocketDebuggerUrl);
await new Promise((ok, fail) => {
  socket.onopen = ok;
  socket.onerror = fail;
});
let id = 0;
const pending = new Map();
const problems = [];
socket.onmessage = ({ data }) => {
  const message = JSON.parse(data);
  if (message.id) {
    const { ok, fail } = pending.get(message.id);
    pending.delete(message.id);
    return message.error ? fail(new Error(message.error.message)) : ok(message.result);
  }
  if (message.method === "Runtime.exceptionThrown")
    problems.push(message.params.exceptionDetails.exception?.description ?? message.params.exceptionDetails.text);
  if (message.method === "Runtime.consoleAPICalled" && message.params.type === "error")
    problems.push(message.params.args.map((arg) => arg.value ?? arg.description).join(" "));
};
const send = (method, params = {}) =>
  new Promise((ok, fail) => {
    pending.set(++id, { ok, fail });
    socket.send(JSON.stringify({ id, method, params }));
  });
const evaluate = async (expression) =>
  (await send("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true })).result.value;

/** The arrow of the mouse, drawn over the page: captures have none. */
const CURSOR = `(() => {
  const node = document.createElement("div");
  node.id = "cursor";
  node.innerHTML = '<svg width="17" height="24" viewBox="0 0 17 24"><path d="M1 1v18.5l4.6-4.3 3 7.3 3.3-1.4-3-7.1H15z" fill="#fff" stroke="#111" stroke-width="1.2" stroke-linejoin="round"/></svg>';
  Object.assign(node.style, { position: "fixed", zIndex: "99", pointerEvents: "none", left: "-40px", top: "0" });
  document.body.append(node);
})()`;

/** Frames of the mouse sweeping from one target to another and back, over the dock. */
async function sweep({ from, to, margin, step, settle }) {
  const targets = await evaluate("window.__targets");
  const clip = await evaluate(
    "(() => { const r = document.querySelector('iframe').getBoundingClientRect(); return { x: r.x, y: r.y, width: r.width, height: r.height, scale: 1 }; })()",
  );
  await evaluate(CURSOR);
  const [start, end, y] = [targets[from].x - margin, targets[to].x + margin, targets[from].y + 6];
  const there = Array.from({ length: Math.floor((end - start) / step) + 1 }, (_, index) => start + index * step);
  const frames = [];
  for (const x of [...there, ...there.slice(1, -1).reverse()]) {
    await send("Input.dispatchMouseEvent", { type: "mouseMoved", x, y });
    await evaluate(`Object.assign(document.getElementById("cursor").style, { left: "${x - 1}px", top: "${y - 1}px" })`);
    await sleep(settle);
    const image = await send("Page.captureScreenshot", { format: "png", clip });
    frames.push(Buffer.from(image.data, "base64"));
  }
  return frames;
}

await send("Page.enable");
await send("Runtime.enable");
mkdirSync(output, { recursive: true });

for (const shot of shots) {
  const { name, query, width = 1600, height = 900, dpr = 1 } = shot;
  problems.length = 0;
  await send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: dpr, mobile: false });
  await send("Emulation.setEmulatedMedia", {
    features: [{ name: "prefers-reduced-motion", value: shot.reducedMotion ? "reduce" : "no-preference" }],
  });
  await send("Input.dispatchMouseEvent", { type: "mouseMoved", x: 1, y: 1 });
  // A shot may use another page of the preview (the compositions of the README).
  await send("Page.navigate", { url: `${base}/${shot.page ?? "index.html"}?${query}` });
  await sleep(150);
  await until(() => evaluate("window.__ready === true"), `${name} ready`);
  for (const step of shot.steps ?? []) {
    if (step.hover || step.click) {
      const targets = await evaluate("window.__targets");
      const target = targets?.[step.hover ?? step.click];
      const at = target ? { x: target.x + (step.dx ?? 0), y: target.y + (step.dy ?? 0) } : { x: step.x, y: step.y };
      await send("Input.dispatchMouseEvent", { type: "mouseMoved", ...at });
      if (step.click) {
        await send("Input.dispatchMouseEvent", { type: "mousePressed", button: "left", clickCount: 1, ...at });
        await send("Input.dispatchMouseEvent", { type: "mouseReleased", button: "left", clickCount: 1, ...at });
      }
    }
    if (step.run) await evaluate(step.run);
    if (step.type) await send("Input.insertText", { text: step.type });
    await sleep(step.wait ?? 600);
  }
  const clip = shot.bottom ? { x: 0, y: height - shot.bottom, width, height: shot.bottom, scale: 1 } : undefined;
  if (shot.sweep) {
    writeFileSync(join(output, `${name}.png`), animate(await sweep(shot.sweep), shot.sweep.delay));
  } else {
    const image = await send("Page.captureScreenshot", { format: "png", ...(clip && { clip }) });
    writeFileSync(join(output, `${name}.png`), Buffer.from(image.data, "base64"));
  }
  console.log(`${name}.png${problems.length ? `  ${problems.length} error(s): ${problems[0].slice(0, 300)}` : ""}`);
}

socket.close();
browser.kill();
server.close();
await sleep(500);
try {
  rmSync(profile, { recursive: true, force: true });
} catch {
  // The browser may still hold a file: the folder is in the temporary directory anyway.
}
process.exit(0);
