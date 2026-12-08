import React from "react";
import ReactDOM from "react-dom/client";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { Bar } from "./bar/Bar";
import { DockTarget } from "./bar/DockTarget";
import { HoverPreview } from "./popup/HoverPreview";
import { Popup } from "./popup/Popup";
import { Settings } from "./settings/Settings";
import { Welcome } from "./welcome/Welcome";
import { WidgetPanel } from "./widgets/WidgetPanel";
import "./styles/tokens.css";
import "./styles/global.css";
import "./i18n";
import { useUiSettings } from "./useUiSettings";

// No native (browser) context menu anywhere: WindDock draws its own menus. Copy and paste keep
// working with the keyboard.
document.addEventListener("contextmenu", (event) => event.preventDefault());

// One page for every window: the settings window, the welcome of the first start, the shared
// popup panel, the frame that marks the middle of the monitor, a widget dock or sidebar, or a bar.
const label = getCurrentWebviewWindow().label;

/** Applies the language and the theme, then shows the window's content. */
function App() {
  useUiSettings();
  if (label === "settings") return <Settings />;
  if (label === "welcome") return <Welcome />;
  if (label === "dock-target") return <DockTarget />;
  if (label === "hover-preview") return <HoverPreview />;
  if (label.startsWith("widget-")) return <WidgetPanel />;
  // Before the bar: any other label shows a dock.
  if (label.startsWith("sidebar-")) return <WidgetPanel sidebar />;
  return label === "popup" ? <Popup /> : <Bar />;
}

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
