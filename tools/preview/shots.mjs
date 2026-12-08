// The screenshots taken by shot.mjs. `bottom` keeps only the bottom strip of the screen.
const close = { width: 1500, height: 520, dpr: 1.5, bottom: 190 };
const popup = { width: 1500, height: 520, dpr: 1 };
const settings = { width: 860, height: 800 };
/** Closes the chat window of the demo: its icon leaves the portrait dock. */
/** Stops the light sweep of every dock halfway, to see it. */
const holdSweep = `for (const frame of document.querySelectorAll("iframe")) {
  const dock = frame.contentDocument.querySelector("[data-orientation]");
  if (dock) Object.assign(dock.style, { animation: "none" }) && dock.style.setProperty("--sweep", "45%");
}`;
/** Opens the theme editor ("Modifier ce thème"). */
const openEditor = `[...document.querySelector("iframe").contentDocument.querySelectorAll("button")]
  .find((button) => button.textContent.startsWith("Modifier"))?.click()`;
/** Chooses the second screen on the Wallpapers page. */
const secondScreen = `document.querySelector("iframe").contentDocument.querySelectorAll('[role="radio"]')[2].click()`;
/** Scrolls the settings down, to the theme editor. */
const toEditor = `for (const frame of document.querySelectorAll("iframe")) {
  for (const node of frame.contentDocument.querySelectorAll("*")) {
    if (node.scrollHeight > node.clientHeight + 40) node.scrollTop = node.scrollHeight;
  }
}`;
const closeChat =
  "(() => { const page = document.querySelector('iframe').contentWindow; page.__emit('windows-changed', page.__windows.filter((item) => item.id !== 6)); })()";
/** Turns the wheel up by `delta` over the dock button whose name starts with `label`. */
const wheelUp = (label, delta) => `(() => {
  const frame = document.querySelector("iframe");
  const button = frame.contentDocument.querySelector('[aria-label^="${label}"]');
  button.dispatchEvent(new frame.contentWindow.WheelEvent("wheel", { deltaY: ${-delta}, bubbles: true }));
})()`;
const next = "document.querySelector('iframe').contentDocument.querySelector('footer button[data-variant=primary]').click()";

/** Focuses the search field (in whichever frame has it) with its text selected. */
const SELECT_SEARCH = `(() => {
  const field = [...document.querySelectorAll("iframe")].map((f) => f.contentDocument.querySelector("input")).find(Boolean);
  field.focus();
  field.select();
})()`;

export const SHOTS = [
  // What a first start shows: nothing pinned, nothing open, nothing playing.
  { name: "dock-first-start", query: "scene=desktop&fresh=1&media=0", width: 1600, height: 900, bottom: 140 },
  // The apps first and empty, then the player: no separator at either end.
  { name: "dock-first-start-apps-first", query: "scene=desktop&fresh=1&elements=windows,media,clock", width: 1600, height: 900, bottom: 140 },
  // Windows asking for attention: on the dock and on the Start screen. The wait lets the three
  // hops end.
  { name: "dock-attention", query: "scene=desktop&attention=1&media=0", width: 1600, height: 900, bottom: 140, steps: [{ wait: 1800 }] },
  { name: "start-attention", query: "scene=start&attention=1&windows=1&media=0", width: 1600, height: 900 },
  // The pictures of the installer, at their exact sizes (see tools/installer/to-bmp.mjs).
  { name: "installer-sidebar", page: "installer.html", query: "part=sidebar", width: 164, height: 314 },
  { name: "installer-header", page: "installer.html", query: "part=header", width: 150, height: 57 },
  { name: "desktop", query: "scene=desktop&windows=1", width: 1600, height: 900 },
  { name: "dock", query: "scene=desktop", ...close },
  { name: "dock-light-wall", query: "scene=desktop&wall=light", ...close },
  // The frosted glass over a colourful wallpaper (the stage blurs as Windows would).
  { name: "dock-glass", query: "scene=desktop&wall=colour", ...close },
  { name: "dock-glass-crystal", query: "scene=desktop&wall=colour&theme=crystal", ...close },
  { name: "dock-glass-off", query: "scene=desktop&wall=colour&blur=0", ...close },
  { name: "dock-glass-portrait", query: "scene=desktop&wall=colour&monitor=display2", width: 1080, height: 520, dpr: 1.5, bottom: 170 },
  // The looks with little behind them, on a busy wallpaper and on a calm one, both ways up.
  ...["limpid", "invisible"].flatMap((theme) => [
    { name: `glass-${theme}`, query: `scene=desktop&wall=colour&theme=${theme}`, ...close },
    { name: `glass-${theme}-dusk`, query: `scene=desktop&theme=${theme}`, ...close },
    { name: `glass-${theme}-light`, query: `scene=desktop&wall=light&theme=${theme}`, ...close },
    { name: `glass-${theme}-portrait`, query: `scene=desktop&wall=colour&theme=${theme}&monitor=display2`, width: 1080, height: 520, dpr: 1.5, bottom: 170 },
  ]),
  { name: "dock-clock-hover", query: "scene=desktop", ...close, steps: [{ hover: "clock" }] },
  { name: "dock-hover", query: "scene=desktop", ...close, steps: [{ hover: "app2" }] },
  { name: "dock-portrait", query: "scene=desktop&monitor=display2", width: 1080, height: 520, dpr: 1.5, bottom: 170 },
  // Caught while an app leaves the dock.
  { name: "dock-leaving", query: "scene=desktop&monitor=display2", width: 1080, height: 520, dpr: 1.5, bottom: 170, steps: [{ run: closeChat, wait: 40 }] },
  { name: "dock-narrow", query: "scene=desktop&monitor=display2", width: 720, height: 520, dpr: 1.5, bottom: 170 },
  // A 1080p laptop at 150%: the widget goes compact and the dock leaves it room.
  { name: "dock-laptop", query: "scene=desktop", width: 1280, height: 520, dpr: 1.5, bottom: 170 },
  { name: "dock-portrait-hover", query: "scene=desktop&monitor=display2", width: 1080, height: 520, dpr: 1.5, bottom: 170, steps: [{ hover: "app3" }] },
  { name: "dock-hover-edge", query: "scene=desktop", ...close, steps: [{ hover: "app0", dx: -20, dy: -20 }] },
  { name: "dock-calm", query: "scene=desktop", ...close, reducedMotion: true, steps: [{ hover: "app2" }] },
  { name: "dock-widget-hover", query: "scene=desktop", ...close, steps: [{ hover: "widget", dx: -30 }] },
  // The band of light that crosses the glass at start-up or with a new theme, held midway.
  ...["default", "midnight", "crystal", "holo", "neon"].map((theme) => (
    { name: `sweep-${theme}`, query: `scene=desktop&theme=${theme}`, ...close, steps: [{ run: holdSweep, wait: 100 }] })),
  // The three widgets in their shared window, on a wide monitor, a laptop and a portrait one.
  { name: "widgets-all", query: "scene=desktop&widgets=weather,system,timer&media=0", width: 1900, height: 520, dpr: 1.25, bottom: 170 },
  { name: "widgets-system-busy", query: "scene=desktop&widgets=system,timer&cpu=93&media=0&devices=0", width: 1600, height: 520, dpr: 1.5, bottom: 170 },
  { name: "widgets-laptop", query: "scene=desktop&widgets=weather,system,timer&media=0&devices=0", width: 1280, height: 520, dpr: 1.5, bottom: 170 },
  { name: "widgets-running", query: "scene=desktop&widgets=weather,system,timer&left=870&media=0", width: 1900, height: 520, dpr: 1.25, bottom: 170 },
  { name: "settings-widgets-all", query: "scene=settings&page=3&widgets=weather,system,batteries,timer&lang=fr", width: 860, height: 900 },
  // The battery rings: alone, among the others, with a laptop, and empty.
  { name: "widgets-batteries", query: "scene=desktop&widgets=batteries", ...close },
  { name: "widgets-batteries-all", query: "scene=desktop&widgets=weather,system,batteries,timer&battery=64&plugged=1", width: 2200, height: 520, dpr: 1, bottom: 170 },
  { name: "widgets-batteries-laptop", query: "scene=desktop&widgets=batteries,timer&battery=14&theme=holo&wall=colour", ...close },
  { name: "widgets-batteries-none", query: "scene=desktop&widgets=weather,batteries&devices=0", ...close },
  // The widgets of the main screen in a sidebar along its edge (sidebar.rs), with every kind.
  { name: "sidebar-right", query: "scene=desktop&sidebar=right&widgets=weather,system,batteries,timer&media=0", width: 1600, height: 900, dpr: 1 },
  { name: "sidebar-left-meters", query: "scene=desktop&sidebar=left&widgets=system,timer&meters=processor,memory,gpu,network&media=0&devices=0", width: 1600, height: 900, dpr: 1.25 },
  { name: "sidebar-brut", query: "scene=desktop&sidebar=right&widgets=weather,system,batteries,timer&theme=brut&wall=light&media=0", width: 1600, height: 900, dpr: 1 },
  { name: "sidebar-crystal", query: "scene=desktop&sidebar=right&widgets=weather,system,timer&theme=crystal&wall=colour&media=0", width: 1600, height: 900, dpr: 1 },
  { name: "sidebar-phosphor", query: "scene=desktop&sidebar=left&widgets=weather,system,batteries,timer&theme=phosphor&media=0", width: 1600, height: 900, dpr: 1 },
  ...["brut", "phosphor", "neon", "crystal"].map((theme) => (
    { name: `widgets-batteries-${theme}`, query: `scene=desktop&widgets=batteries,system&theme=${theme}&wall=colour`, ...close })),
  ...["crystal", "neon", "brut", "phosphor", "midnight", "invisible"].map((theme) => (
    { name: `widgets-theme-${theme}`, query: `scene=desktop&widgets=weather,system,timer&left=870&media=0&devices=0&theme=${theme}&wall=dusk`, width: 1700, height: 520, dpr: 1.5, bottom: 170 })),
  // The widget System with more figures: one ring each, in French, on a laptop, and a card without counters.
  { name: "widgets-meters", query: "scene=desktop&widgets=system,weather&meters=processor,memory,gpu,disk&media=0&devices=0", width: 1900, height: 520, dpr: 1.25, bottom: 170 },
  { name: "widgets-meters-network", query: "scene=desktop&widgets=system&meters=gpu,network&lang=fr&media=0&devices=0&theme=chameleon&wall=dusk", width: 1900, height: 520, dpr: 1.25, bottom: 170 },
  { name: "widgets-meters-laptop", query: "scene=desktop&widgets=system,timer&meters=processor,memory,gpu,network&gpu=0&media=0&devices=0", width: 1366, height: 520, dpr: 1.25, bottom: 170 },
  { name: "settings-widgets-meters", query: "scene=settings&page=3&widgets=system,timer&meters=processor,gpu,disk&lang=fr", width: 860, height: 1300 },
  // Each widget in its own dock: on both sides of the dock, and all on one side.
  { name: "widgets-split", query: "scene=desktop&widgets=weather,system,timer&split=1&sides=left,right,right&media=0&devices=0", width: 1900, height: 520, dpr: 1.25, bottom: 170 },
  { name: "widgets-split-laptop", query: "scene=desktop&widgets=system,batteries&split=1&media=0", width: 1366, height: 520, dpr: 1.25, bottom: 170 },
  { name: "settings-widgets-split", query: "scene=settings&page=3&widgets=weather,system,timer&split=1&lang=fr", width: 860, height: 1100 },
  { name: "settings-widgets-sidebar", query: "scene=settings&page=3&widgets=weather,system,timer&sidebar=right&lang=fr", width: 860, height: 700 },
  { name: "widgets-portrait", query: "scene=desktop&monitor=display2&widget=1&widgets=system,timer&left=870&media=0&devices=0&elements=start,windows,clock", width: 1080, height: 520, dpr: 1.5, bottom: 170 },
  { name: "popup-volume", query: "scene=popup&kind=volume", ...popup },
  { name: "popup-bluetooth", query: "scene=popup&kind=bluetooth", ...popup },
  { name: "popup-network", query: "scene=popup&kind=network", ...popup },
  // A laptop: its battery joins the system buttons (low and off mains: red; plugged: a bolt).
  { name: "dock-battery", query: "scene=desktop&battery=14&media=0", width: 1600, height: 900, bottom: 140, dpr: 2 },
  { name: "dock-battery-plugged", query: "scene=desktop&battery=64&plugged=1&media=0&devices=0", width: 1600, height: 900, bottom: 140, dpr: 2 },
  // The network button: Ethernet, a weak Wi-Fi, offline.
  { name: "dock-wired", query: "scene=desktop&wired=1&media=0&devices=0", width: 1600, height: 900, bottom: 140, dpr: 2 },
  { name: "dock-weak-wifi", query: "scene=desktop&signal=2&media=0&devices=0", width: 1600, height: 900, bottom: 140, dpr: 2 },
  { name: "dock-offline", query: "scene=desktop&radios=0&media=0&devices=0", width: 1600, height: 900, bottom: 140, dpr: 2 },
  // Sound muted: the dock says so.
  { name: "dock-muted", query: "scene=desktop&muted=1&media=0&devices=0", width: 1600, height: 900, bottom: 140, dpr: 2 },
  // The wheel over the speaker: the level shows above it.
  { name: "dock-volume-wheel", query: "scene=desktop&media=0&devices=0", width: 1600, height: 900, bottom: 190, dpr: 1.5, steps: [{ run: wheelUp("Volume", 500) }, { wait: 500 }] },
  { name: "popup-bluetooth-off", query: "scene=popup&kind=bluetooth&radios=0", ...popup },
  { name: "popup-network-off", query: "scene=popup&kind=network&radios=0&lang=fr&anchor=Pas", ...popup },
  { name: "popup-app-menu", query: "scene=popup&kind=app-menu", ...popup },
  { name: "popup-dock-menu", query: "scene=popup&kind=dock-menu&lang=fr&anchor=Volume", ...popup },
  ...["brut", "holo", "phosphor", "invisible"].map((theme) => (
    { name: `popup-dock-menu-${theme}`, query: `scene=popup&kind=dock-menu&anchor=Volume&theme=${theme}&wall=colour`, ...popup })),
  { name: "popup-forecast", query: "scene=popup&kind=forecast&lang=fr", width: 1500, height: 640 },
  { name: "popup-forecast-crystal", query: "scene=popup&kind=forecast&theme=crystal", width: 1500, height: 640 },
  { name: "popup-search", query: "scene=popup&kind=search&anchor=Start", width: 1500, height: 640 },
  // The search also finds pages of Windows Settings (here in French: "écran").
  {
    name: "popup-search-settings",
    query: "scene=popup&kind=search&anchor=Démarrer&lang=fr",
    width: 1500,
    height: 640,
    steps: [{ run: SELECT_SEARCH }, { type: "ecr" }],
  },
  { name: "popup-overflow", query: "scene=popup&kind=apps-overflow&anchor=Browser", ...popup },
  { name: "popup-issues", query: "scene=popup&kind=config-issues&issues=1&anchor=Wi-Fi", ...popup },
  { name: "popup-calendar", query: "scene=popup&kind=calendar", width: 1500, height: 640 },
  { name: "popup-calendar-fr", query: "scene=popup&kind=calendar&lang=fr&anchor=Afficher le calendrier", width: 1500, height: 640 },
  { name: "popup-update", query: "scene=popup&kind=update&update=1&anchor=Wi-Fi", ...popup },
  { name: "hover", query: "scene=hover", ...popup },
  // Resting on an app with no window: its name, over it.
  { name: "hover-name", query: "scene=desktop&lang=fr&media=0", width: 1600, height: 900, bottom: 190, dpr: 1.5, steps: [{ hover: "app0" }, { wait: 900 }] },
  { name: "start", query: "scene=start&windows=1", width: 1600, height: 900 },
  // The second tile under the mouse: it rises and shows its close button.
  { name: "start-hover", query: "scene=start&windows=1", width: 1600, height: 900, steps: [{ hover: "tile", x: 399, y: 345 }] },
  {
    name: "start-search",
    query: "scene=start&windows=1",
    width: 1600,
    height: 900,
    steps: [{ run: "document.querySelector('iframe').contentDocument.querySelector('input').focus()" }, { type: "co" }],
  },
  {
    name: "start-search-settings",
    query: "scene=start&windows=1",
    width: 1600,
    height: 900,
    steps: [{ run: SELECT_SEARCH }, { type: "so" }],
  },
  // The Start screen of a first start: no window, nothing pinned, no history.
  { name: "start-first-start", query: "scene=start&fresh=1&media=0", width: 1600, height: 900 },
  { name: "start-portrait", query: "scene=start&monitor=display2", width: 1080, height: 1700, dpr: 0.6 },
  { name: "settings-general", query: "scene=settings", ...settings },
  { name: "settings-appearance", query: "scene=settings&page=1", ...settings },
  // The wallpapers: all screens, one upright, after a choice; and each at the size of screens.
  { name: "settings-wallpapers", query: "scene=settings&page=2&lang=fr", ...settings, steps: [{ wait: 2500 }] },
  { name: "settings-wallpapers-chosen", query: "scene=settings&page=2&chosen=dunes&slideshow=1", ...settings, steps: [{ wait: 2500 }] },
  { name: "settings-wallpapers-portrait", query: "scene=settings&page=2&lang=fr&chosen=aurora", ...settings, steps: [{ run: secondScreen, wait: 2500 }] },
  { name: "settings-wallpapers-bottom", query: "scene=settings&page=2&lang=fr&chosen=glass&theme=crystal", ...settings, steps: [{ wait: 2000 }, { run: toEditor, wait: 600 }] },
  { name: "wallpapers", page: "walls.html", query: "", width: 1040, height: 2900, steps: [{ wait: 500 }] },
  // The one that follows the time, hour by hour, then under the dock in the evening.
  { name: "wallpapers-day", page: "walls.html", query: "day=1", width: 1316, height: 1580, steps: [{ wait: 500 }] },
  { name: "wallpaper-daylight", query: "scene=desktop&wall=builtin:daylight&at=19:00", width: 1600, height: 900, steps: [{ wait: 300 }] },
  { name: "wallpaper-daylight-night", query: "scene=desktop&wall=builtin:daylight&at=22:40&theme=horizon", width: 1600, height: 900, steps: [{ wait: 300 }] },
  { name: "wallpaper-daylight-portrait", query: "scene=desktop&wall=builtin:daylight&at=07:00&monitor=display2", width: 864, height: 1536, steps: [{ wait: 300 }] },
  ...["contours", "dunes", "aurora", "glass", "bokeh", "shapes", "scope"].flatMap((id) => [
    { name: `wallpaper-${id}`, query: `scene=desktop&wall=builtin:${id}&theme=default`, width: 1600, height: 900, steps: [{ wait: 300 }] },
  ]),
  // The theme editor, for a theme of one's own: plain, and with automatic colours.
  { name: "settings-editor", query: "scene=settings&page=1&custom=midnight&lang=fr", width: 860, height: 800, steps: [{ run: openEditor, wait: 400 }, { run: toEditor, wait: 300 }] },
  { name: "settings-editor-adaptive", query: "scene=settings&page=1&custom=chameleon&lang=fr", width: 860, height: 800, steps: [{ run: openEditor, wait: 400 }, { run: toEditor, wait: 300 }] },
  { name: "settings-widgets", query: "scene=settings&page=3", ...settings },
  { name: "settings-monitor", query: "scene=settings&page=4", ...settings },
  { name: "settings-monitor-portrait", query: "scene=settings&page=5", ...settings },
  // The chameleon takes the colours of each wallpaper.
  ...["dusk", "forest", "colour", "light", "dark"].map((wall) => (
    { name: `chameleon-${wall}`, query: `scene=desktop&theme=chameleon&wall=${wall}`, ...close })),
  // "Horizon" through the day.
  ...["02:00", "07:00", "09:41", "13:00", "17:00", "19:30", "21:30"].map((at) => (
    { name: `horizon-${at.replace(":", "")}`, query: `scene=desktop&theme=horizon&at=${at}`, ...close })),
  { name: "chameleon-portrait", query: "scene=desktop&theme=chameleon&wall=forest&monitor=display2", width: 1080, height: 520, dpr: 1.5, bottom: 170 },
  // The bold looks on a busy wallpaper, where they differ most.
  ...["neon", "holo", "brut", "phosphor"].flatMap((theme) => [
    { name: `bold-${theme}`, query: `scene=desktop&theme=${theme}`, ...close, steps: [{ hover: "app2" }] },
    { name: `bold-${theme}-colour`, query: `scene=desktop&wall=colour&theme=${theme}`, ...close },
    { name: `bold-${theme}-portrait`, query: `scene=desktop&wall=colour&theme=${theme}&monitor=display2`, width: 1080, height: 520, dpr: 1.5, bottom: 170 },
  ]),
  // Every shipped theme on the dock, a popup, the Start screen and the settings.
  ...["limpid", "invisible", "chameleon", "horizon", "crystal", "midnight", "aurora", "ember", "neon", "holo", "brut", "phosphor"].flatMap((theme) => [
    { name: `theme-${theme}-dock`, query: `scene=desktop&theme=${theme}`, ...close, steps: [{ hover: "app2" }] },
    { name: `theme-${theme}-popup`, query: `scene=popup&kind=network&theme=${theme}`, ...popup },
    { name: `theme-${theme}-start`, query: `scene=start&windows=1&theme=${theme}`, width: 1600, height: 900 },
    { name: `theme-${theme}-settings`, query: `scene=settings&page=1&theme=${theme}`, ...settings },
  ]),
  { name: "theme-crystal-light-wall", query: "scene=desktop&theme=crystal&wall=light", ...close },
  // The welcome of the first start, step by step.
  { name: "welcome-1", query: "scene=welcome&lang=fr", ...settings, steps: [{ wait: 1600 }] },
  { name: "welcome-2", query: "scene=welcome&lang=fr", ...settings, steps: [{ run: next }] },
  { name: "welcome-3", query: "scene=welcome&lang=fr", ...settings, steps: [{ run: next }, { run: next }] },
  // A development build says that only the installed app changes the Windows start-up.
  { name: "welcome-3-dev", query: "scene=welcome&lang=fr&installed=0", ...settings, steps: [{ run: next }, { run: next }] },
  { name: "welcome-en-1", query: "scene=welcome&theme=crystal", ...settings, steps: [{ wait: 1600 }] },
  { name: "welcome-en-3", query: "scene=welcome&theme=aurora", ...settings, steps: [{ run: next }, { run: next }] },
  // The pictures of the README (copied to docs/images/).
  { name: "readme-hero", page: "compose.html", query: "layout=hero", width: 1600, height: 840, dpr: 1.25 },
  { name: "readme-themes", page: "compose.html", query: "layout=themes", width: 1400, height: 808, dpr: 1.25 },
  { name: "readme-widgets", page: "compose.html", query: "layout=widgets", width: 1000, height: 432, dpr: 1.5 },
  // Animated: the mouse sweeps the dock, which shows the magnification wave and the light.
  {
    name: "readme-wave",
    query: "scene=desktop&widget=0&wall=dusk&media=1",
    width: 1100,
    height: 220,
    dpr: 1.25,
    sweep: { from: "app0", to: "app5", margin: 70, step: 12, settle: 110, delay: 40 },
  },
  { name: "readme-start", query: "scene=start&windows=1&wall=dusk&calm=1", width: 1600, height: 900, dpr: 1.25 },
];
