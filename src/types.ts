// TypeScript mirrors of the Rust structs exchanged with the backend.

export type Orientation = "landscape" | "portrait";

export type BarPosition = "bottom";

/** Items a bar can show (`BarElement` in src-tauri/src/config.rs). */
export type BarElement = "start" | "windows" | "clock";

/** What a bar needs to lay itself out (`BarContext` in src-tauri/src/bars.rs). */
export interface BarContext {
  monitor_id: string;
  orientation: Orientation;
  scale_factor: number;
  position: BarPosition;
  elements: BarElement[];
}
