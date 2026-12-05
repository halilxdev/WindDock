**🇫🇷 [Lire en français](README.fr.md)**

# WindDock

A Windows 11 taskbar replacement: an Apple-style glass dock, **one dock per monitor**, built for multi-monitor setups with different orientations (one landscape, one portrait), which Windows handles poorly.

> **Status: in development.** Nothing is released yet. The first versions will be published in [GitHub Releases](https://github.com/halilxdev/WindDock/releases).

## Features

- **One dock per monitor**: each monitor gets its own, adapted to its orientation (landscape or portrait) and DPI scale. Monitors can be plugged in and out while it runs.
- **"Deep graphite" glass look**: floating dock with rounded corners, soft shadow, spring animations (turned off when Windows asks for fewer animations).
- **Open windows** grouped by app, on the dock of their monitor or on every dock; click to bring to front or minimize, preview on hover.
- **Pinned apps**, the same on every dock: pin / unpin with a right click, reorder by drag and drop.
- **Start screen** (Windows key or Start button): keyboard search, open windows as thumbnails, pinned and most used apps, power actions.
- **Media player** in the dock (title, cover, play / pause, previous / next).
- **Volume, Bluetooth and Wi-Fi**: quick popups, battery of connected Bluetooth devices.
- **Hidden dock** (per monitor): it only shows up when the mouse touches the bottom of the screen. The dock also steps aside for full-screen apps (video, games).
- **Movable dock**: drag it horizontally, it snaps to the centre, its position is remembered per monitor.
- **Weather widget** attached to the dock (Open-Meteo data, only the chosen city is sent).
- **Settings and themes**: settings window (language, theme, and per monitor: dock on/off, shown elements and their order), theme editor, import / export, live reload of the configuration.
- **Native taskbar replacement**: WindDock hides the Windows taskbar (can be turned off), with an emergency shortcut **`Ctrl+Alt+Shift+F12`** that restores it and quits the app.
- **Report a bug** from the settings: a pre-filled GitHub issue that you review before it opens in your browser.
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
