[🇫🇷 Version française](README.md)

# WindDock

A glass-style taskbar replacement for Windows 11, with one bar per monitor.

> **Status: early development.** Nothing is released yet.

## Goals

- Apple-inspired glass look (acrylic/Mica blur) and heavy customization through themes.
- One bar per screen, adapting to each monitor's orientation (landscape or portrait) and DPI.
- English and French interface.
- An Install Wizard for Windows 11, made simple for everyone: a single `.exe` published in GitHub Releases, installed in a few clicks.

## Tech stack

Tauri 2 (Rust backend) with a React + TypeScript + Vite frontend.

## Roadmap

See the checklist in [AGENTS.md](AGENTS.md). Short version: scaffold, glass bar, multi-monitor, open windows, basics (start button, pinned apps, clock), native taskbar replacement, settings and themes.

## Development

Requirements: Windows 11, Visual Studio Build Tools 2022 (C++ desktop workload), Rust (stable-msvc), Node.js LTS, Git.

```
npm install
npm run tauri dev
npm run tauri build
```

## Safety

WindDock does not inject into `explorer.exe`, does not require administrator rights and does not touch `HKLM`. The registry is only modified in the user's own part (`HKCU`), for documented and reversible settings (for example the "start with Windows" option). Hiding the native taskbar will only ship with an emergency shortcut and automatic restoration.

## License

To be defined.
