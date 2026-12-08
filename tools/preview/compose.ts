// Several screens in one picture, for the README: compose.html?layout=hero|themes|widgets
// Each screen is a stage (index.html) shown scaled down.
const query = new URLSearchParams(location.search);
const layout = query.get("layout") ?? "hero";
const lang = query.get("lang") ?? "en";
const stages: HTMLIFrameElement[] = [];

/** A stage of `width` x `height` logical pixels, shown `shown` pixels wide at (x, y). */
function screen(params: string, width: number, height: number, x: number, y: number, shown: number) {
  const scale = shown / width;
  const box = document.createElement("div");
  box.className = "screen";
  Object.assign(box.style, { left: `${x}px`, top: `${y}px`, width: `${shown}px`, height: `${height * scale}px` });
  const stage = document.createElement("iframe");
  stage.src = `./index.html?${params}&lang=${lang}`;
  Object.assign(stage.style, { width: `${width}px`, height: `${height}px`, transform: `scale(${scale})` });
  box.append(stage);
  document.body.append(box);
  stages.push(stage);
  return stage;
}

function label(text: string, x: number, y: number) {
  const node = document.createElement("div");
  node.className = "name";
  node.textContent = text;
  Object.assign(node.style, { left: `${x}px`, top: `${y}px` });
  document.body.append(node);
}

type Stage = Window & { __ready?: boolean };

const wait = (ms: number) => new Promise((done) => setTimeout(done, ms));

/** The mouse over an app of a dock: the magnification wave, as the user sees it. */
function wave(stage: HTMLIFrameElement, index: number) {
  const frames = stage.contentDocument?.querySelectorAll("iframe") ?? [];
  const dock = frames[0]?.contentDocument;
  const app = dock?.querySelectorAll<HTMLElement>("[data-key]")[index];
  if (!app) return;
  const box = app.getBoundingClientRect();
  const view = app.ownerDocument.defaultView as Window & typeof globalThis;
  app.parentElement?.dispatchEvent(
    new view.PointerEvent("pointermove", { clientX: box.left + box.width / 2, clientY: box.top + box.height / 2 }),
  );
}

async function main() {
  let hero: HTMLIFrameElement | null = null;
  if (layout === "hero") {
    // A 1080p screen at 150%, and a second one turned upright at 125%. Nothing minimized
    // (`calm`): a dimmed icon would read as a broken one in a picture.
    hero = screen("scene=desktop&windows=1&wall=dusk&calm=1&monitor=display1", 1280, 720, 48, 132, 1040);
    screen("scene=desktop&windows=1&wall=dusk&calm=1&monitor=display2", 864, 1536, 1130, 40, 420);
  } else if (layout === "widgets") {
    // The widgets close up beside a short dock, in three looks.
    ["default", "midnight", "crystal"].forEach((theme, row) => {
      const stage = screen(
        `scene=desktop&elements=start,clock&widgets=weather,system,batteries,timer&left=1118&theme=${theme}&wall=dusk`,
        2100,
        122,
        24,
        20 + row * 138,
        2100,
      );
      // Only the part with the dock and its widgets.
      const box = stage.parentElement!;
      Object.assign(box.style, { width: "952px", border: "none" });
      stage.style.marginLeft = "-880px";
    });
  } else {
    const names: Record<string, [string, string]> = {
      default: ["Graphite", "Graphite"],
      limpid: ["Clear", "Limpide"],
      invisible: ["Invisible", "Invisible"],
      chameleon: ["Chameleon", "Caméléon"],
      horizon: ["Horizon", "Horizon"],
      crystal: ["Crystal", "Cristal"],
      midnight: ["Midnight", "Minuit"],
      aurora: ["Aurora", "Aurore"],
      ember: ["Ember", "Braise"],
      neon: ["Neon", "Néon"],
      holo: ["Holographic", "Holographique"],
      brut: ["Brutalist", "Brut"],
      phosphor: ["Phosphor", "Phosphore"],
    };
    // Two columns: a name over each strip of wallpaper.
    Object.entries(names).forEach(([theme, [en, fr]], index) => {
      const x = 24 + (index % 2) * 688;
      const y = 18 + Math.floor(index / 2) * 112;
      // "Horizon" shown at sunset (the other pictures are taken in the morning).
      const time = theme === "horizon" ? "&at=19:30" : "";
      const strip = screen(`scene=desktop&theme=${theme}&wall=dusk&widget=0&monitor=display1${time}`, 1060, 122, x, y + 24, 664);
      // A plain strip of wallpaper, not a monitor.
      strip.parentElement!.style.border = "none";
      label(lang === "fr" ? fr : en, x + 6, y);
    });
  }
  for (const stage of stages) {
    while (!(stage.contentWindow as Stage | null)?.__ready) await wait(100);
  }
  if (hero) wave(hero, 2);
  await wait(600);
  (window as Stage).__ready = true;
}

void main();
