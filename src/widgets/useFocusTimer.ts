import { useCallback, useEffect, useRef, useState } from "react";

/** Where a focus session stands. Times are in milliseconds. */
export type Session =
  | { state: "idle" }
  | { state: "running"; ends: number }
  | { state: "paused"; left: number }
  | { state: "done" };

interface Saved {
  session: Session;
  /** Length chosen with the wheel, in minutes, for the next sessions. */
  minutes?: number;
}

const MINUTE = 60_000;
const SECOND = 1000;

/** Kept across reloads of the page (the window may be rebuilt while a session runs). A session
 *  that ended while WindDock was not there is forgotten: no chime for old news. */
function load(key: string): Saved {
  try {
    const saved = JSON.parse(window.localStorage.getItem(key) ?? "null") as Saved | null;
    if (saved?.session?.state) {
      const stale = saved.session.state === "running" && saved.session.ends < Date.now() - MINUTE;
      return stale ? { ...saved, session: { state: "idle" } } : saved;
    }
  } catch {
    // Unreadable: start again.
  }
  return { session: { state: "idle" } };
}

/** Two soft notes. The audio context comes from the click that started the session. */
function chime(audio: AudioContext) {
  [880, 1318.5].forEach((pitch, index) => {
    const at = audio.currentTime + index * 0.18;
    const tone = audio.createOscillator();
    const volume = audio.createGain();
    tone.frequency.value = pitch;
    volume.gain.setValueAtTime(0, at);
    volume.gain.linearRampToValueAtTime(0.14, at + 0.02);
    volume.gain.exponentialRampToValueAtTime(0.001, at + 0.9);
    tone.connect(volume).connect(audio.destination);
    tone.start(at);
    tone.stop(at + 0.95);
  });
}

/**
 * The focus timer of a monitor: a click starts, pauses, resumes or acknowledges the end; the
 * wheel changes the length while it is idle.
 */
export function useFocusTimer(key: string, minutes: number, sound: boolean) {
  const [saved, setSaved] = useState<Saved>(() => load(key));
  const [now, setNow] = useState(() => Date.now());
  const audio = useRef<AudioContext | null>(null);
  const { session } = saved;
  const length = (saved.minutes ?? minutes) * MINUTE;

  useEffect(() => {
    window.localStorage.setItem(key, JSON.stringify(saved));
  }, [key, saved]);

  // A length set in the settings wins over the one turned with the wheel before.
  const configured = useRef(minutes);
  useEffect(() => {
    if (configured.current === minutes) return;
    configured.current = minutes;
    setSaved((old) => ({ session: old.session }));
  }, [minutes]);

  const left =
    session.state === "running"
      ? Math.max(session.ends - now, 0)
      : session.state === "paused"
        ? session.left
        : session.state === "done"
          ? 0
          : length;

  useEffect(() => {
    if (session.state !== "running") return;
    setNow(Date.now());
    const timer = window.setInterval(() => setNow(Date.now()), SECOND / 4);
    return () => window.clearInterval(timer);
  }, [session.state]);

  useEffect(() => {
    if (session.state !== "running" || now < session.ends) return;
    if (sound) {
      audio.current ??= new AudioContext();
      chime(audio.current);
    }
    setSaved((old) => ({ ...old, session: { state: "done" } }));
  }, [session, now, sound]);

  const toggle = useCallback(() => {
    if (sound) {
      audio.current ??= new AudioContext();
      void audio.current.resume();
    }
    const at = Date.now();
    setNow(at);
    setSaved((old) => {
      switch (old.session.state) {
        case "idle":
          return { ...old, session: { state: "running", ends: at + (old.minutes ?? minutes) * MINUTE } };
        case "running":
          return { ...old, session: { state: "paused", left: Math.max(old.session.ends - at, 0) } };
        case "paused":
          return { ...old, session: { state: "running", ends: at + old.session.left } };
        case "done":
          return { ...old, session: { state: "idle" } };
      }
    });
  }, [minutes, sound]);

  const reset = useCallback(() => setSaved((old) => ({ ...old, session: { state: "idle" } })), []);

  /** One minute more or less, between 1 and 180, while no session runs. */
  const adjust = useCallback(
    (steps: number) =>
      setSaved((old) =>
        old.session.state === "idle"
          ? { ...old, minutes: Math.min(Math.max((old.minutes ?? minutes) + steps, 1), 180) }
          : old,
      ),
    [minutes],
  );

  return { session: session.state, left, length, toggle, reset, adjust };
}

/** `25:00`, rounded up so that the last second shows as 0:01. */
export function clock(left: number): string {
  const seconds = Math.ceil(left / SECOND);
  return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, "0")}`;
}
