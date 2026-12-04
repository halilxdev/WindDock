import React from "react";
import ReactDOM from "react-dom/client";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { Bar } from "./bar/Bar";
import { Popup } from "./popup/Popup";
import { Settings } from "./settings/Settings";
import "./styles/tokens.css";
import "./styles/global.css";
import "./i18n";
import { useUiSettings } from "./useUiSettings";

// One page for every window: the settings window, the shared popup panel, or a bar.
const label = getCurrentWebviewWindow().label;

/** Applies the language and the theme, then shows the window's content. */
function App() {
  useUiSettings();
  if (label === "settings") return <Settings />;
  return label === "popup" ? <Popup /> : <Bar />;
}

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
