// Makes the page deterministic and offline, then starts the real app.
import { weatherAnswer, WINDOWS } from "./demo";

// For the shots that change the open windows (see `__emit` in event.ts).
(window as unknown as { __windows: unknown }).__windows = WINDOWS;

const realFetch = window.fetch.bind(window);
window.fetch = async (input, init) => {
  const url = String(input instanceof Request ? input.url : input);
  if (url.includes("open-meteo.com")) return new Response(JSON.stringify(weatherAnswer(url)));
  return realFetch(input, init);
};

// A fixed clock keeps the screenshots identical from one run to the next (`at=19:30`: another
// time of day, for the "Horizon" look).
const AT = new URLSearchParams(location.search).get("at") ?? "09:41";
const NOW = new Date(`2026-03-12T${AT}:00`).getTime();
const RealDate = Date;
window.Date = class extends RealDate {
  constructor(...args: unknown[]) {
    if (args.length) super(...(args as [number]));
    else super(NOW);
  }
  static now() {
    return NOW;
  }
} as DateConstructor;

// `left=870`: a focus session with that many seconds left (the clock being fixed, it stays).
const left = Number(new URLSearchParams(location.search).get("left"));
if (left) {
  window.localStorage.setItem("winddock.timer.display1", JSON.stringify({ session: { state: "running", ends: NOW + left * 1000 } }));
} else {
  window.localStorage.removeItem("winddock.timer.display1");
}

void import("../../../src/main");
