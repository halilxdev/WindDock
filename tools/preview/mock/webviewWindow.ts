import { windowLabel } from "./backend";
import { listen } from "./event";

export function getCurrentWebviewWindow() {
  return { label: windowLabel(), listen };
}
