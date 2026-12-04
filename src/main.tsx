import React from "react";
import ReactDOM from "react-dom/client";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { Bar } from "./bar/Bar";
import { Popup } from "./popup/Popup";
import "./styles/global.css";
import "./i18n";

// One page for every window: the shared popup shows a panel, the others are bars.
const isPopup = getCurrentWebviewWindow().label === "popup";

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>{isPopup ? <Popup /> : <Bar />}</React.StrictMode>,
);
