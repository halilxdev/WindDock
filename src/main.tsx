import React from "react";
import ReactDOM from "react-dom/client";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { Bar } from "./bar/Bar";
import { Popup } from "./popup/Popup";
import "./styles/global.css";
import "./i18n";
import { useUiSettings } from "./useUiSettings";

// One page for every window: the shared popup shows a panel, the others are bars.
const isPopup = getCurrentWebviewWindow().label === "popup";

/** Applies the language and the theme, then shows the window's content. */
function App() {
  useUiSettings();
  return isPopup ? <Popup /> : <Bar />;
}

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
