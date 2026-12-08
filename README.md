**🇫🇷 [Lire en français](README.fr.md)**

# WindDock

A Windows 11 taskbar replacement: an Apple-style glass dock, **one dock per monitor**, built for multi-monitor setups with different orientations (one landscape, one portrait), which Windows handles poorly.

> **Status: in development.** Nothing is released yet. The first versions will be published in [GitHub Releases](https://github.com/halilxdev/WindDock/releases).

![WindDock on a landscape and a portrait monitor, each with its own dock](docs/images/hero.png)

*One dock per monitor, each adapted to its screen. The pictures show WindDock's real interface with demo apps and a drawn wallpaper (see `tools/preview/`).*

## Alive under the mouse

![The mouse sweeps the dock: the icons swell as it passes and the glass catches the light](docs/images/wave.png)

## Thirteen themes, or your own

![The dock in its thirteen built-in themes: Graphite, Clear, Invisible, Chameleon, Horizon, Crystal, Midnight, Aurora, Ember, Neon, Holographic, Brutalist and Phosphor](docs/images/themes.png)

From calm graphite to a brutalist yellow slab or an amber CRT screen. **Chameleon** takes the colours of each monitor's wallpaper, **Horizon** follows the time of day. Pick one by looking, in the settings or with a right click on the dock. Or start from any of them and make yours in the theme editor, then export it to share.

## Widgets beside the dock

![Beside the dock: weather, processor and memory, battery rings of the devices and a focus timer, in three themes](docs/images/widgets.png)

A small dock next to the dock, in the same glass: the weather and its forecast, processor and memory, the charge of your devices, and a focus timer. Each one is turned on in the settings (main monitor for now).

## A Start screen that shows your windows

![The Start screen: search, open windows as pictures, pinned and most used apps, power actions](docs/images/start.png)

## Features

- **One dock per monitor**: each monitor gets its own, adapted to its orientation (landscape or portrait) and DPI scale. Monitors can be plugged in and out while it runs.
- **"Deep graphite" frosted glass**: floating dock over Windows' own blur, with grain, rounded corners and soft shadow, calm at rest and alive under the mouse (icons swell as you pass, light follows the pointer, spring animations; all turned off when Windows asks for fewer animations).
- **Open windows** grouped by app, on the dock of their monitor or on every dock; click to bring to front or minimize, preview on hover (or the name of a closed app). An app asking for attention lights up in orange.
- **Pinned apps**, the same on every dock: pin / unpin with a right click, reorder by drag and drop. Shift+click or middle click opens a new window.
- **Start screen** (Windows key or Start button): keyboard search of apps and Windows settings pages, open windows as pictures (with their tab count, close in one click), pinned and most used apps, power actions.
- **Media player** in the dock (title, cover, play / pause, previous / next); the colours of the cover light the glass while it plays (can be turned off per monitor).
- **Volume, Bluetooth and Wi-Fi**: quick popups, mouse wheel on the speaker, live icons, battery of connected Bluetooth devices, and of your laptop.
- **Calendar** (and the notification center) a click away on the clock; **Task Manager** a right click away on the dock.
- **Hidden dock** (per monitor): it only shows up when the mouse touches the bottom of the screen. The dock also steps aside for full-screen apps (video, games).
- **Movable dock**: drag it horizontally, it snaps to the centre, its position is remembered per monitor.
- **Widgets** attached to the dock: weather with a six-day forecast on click (Open-Meteo data, only the chosen city is sent), processor and memory, battery rings, focus timer; compact on small screens.
- **Settings and themes**: theme gallery with thirteen built-in themes, theme editor, import / export, per monitor choices (dock on/off, shown elements and their order) with a preview of each screen, live reload of the configuration.
- **Welcome tour** on the first start: your screens, your theme, the few gestures to know, and whether to start with Windows.
- **Native taskbar replacement**: WindDock hides the Windows taskbar (can be turned off), with an emergency shortcut **`Ctrl+Alt+Shift+F12`** that restores it and quits the app.
- **Report a bug** from the settings: a pre-filled GitHub issue that you review before it opens in your browser.
- **Wallpapers**: a built-in one or your own picture, drawn at the exact size of each screen (landscape and portrait alike), on one screen or all, and your previous wallpapers back in one click. One of them follows the time: the sun rises and sets on your desktop.
- **English and French** interface (Windows language by default).

## Installation

No installer yet: it will be published in [GitHub Releases](https://github.com/halilxdev/WindDock/releases) (a single `.exe`, per-user install, no administrator rights). Meanwhile, you can build from source (see below).

## Safety

- **No administrator rights**, no injection into `explorer.exe`, no writes to `HKLM`.
- The registry is only changed in the user's own part (`HKCU`), for documented and reversible settings (see `docs/DECISIONS.md`).
- The native taskbar is **always restored**: when the app closes, if it crashes, and with the emergency shortcut **`Ctrl+Alt+Shift+F12`**.
- Nothing is sent without your action: the weather only queries Open-Meteo once a city is chosen, and a bug report only leaves when you open it yourself on GitHub.

## Building from source

Requirements: Windows 11, Visual Studio Build Tools 2022 ("Desktop development with C++" workload), Rust (`stable-msvc`), Node.js LTS, Git.

```
npm install
npm run tauri dev     # run in development
npm run tauri build   # release build + NSIS installer
```

Stack: Tauri 2 (Rust backend) and React + TypeScript + Vite. Architecture: `docs/ARCHITECTURE.md` (in French).

## License

[MIT](LICENSE) © 2026 halilxdev
