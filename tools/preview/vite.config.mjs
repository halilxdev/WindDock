// Builds the interface preview: the real React pages with a fake Tauri backend (mock/), for
// screenshots in a headless browser (see shot.mjs). Not part of the app.
import { fileURLToPath } from "node:url";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

const here = (path) => fileURLToPath(new URL(path, import.meta.url));

export default defineConfig({
  root: here("."),
  base: "./",
  plugins: [react()],
  resolve: {
    alias: {
      "@tauri-apps/api/core": here("./mock/core.ts"),
      "@tauri-apps/api/event": here("./mock/event.ts"),
      "@tauri-apps/api/webviewWindow": here("./mock/webviewWindow.ts"),
    },
  },
  build: {
    outDir: here("../../node_modules/.cache/winddock-preview"),
    emptyOutDir: true,
    rollupOptions: {
      input: { stage: here("./index.html"), app: here("./app.html"), compose: here("./compose.html"), installer: here("./installer.html"), walls: here("./walls.html") },
    },
  },
  logLevel: "warn",
});
