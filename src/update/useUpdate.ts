import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useState } from "react";
import type { UpdateProgress, UpdateStatus } from "../types";

/** The state of the updates, kept up to date (`null` until the first answer). */
export function useUpdateStatus(): [UpdateStatus | null, (status: UpdateStatus) => void] {
  const [status, setStatus] = useState<UpdateStatus | null>(null);
  useEffect(() => {
    let active = true;
    void invoke<UpdateStatus>("update_status").then((value) => active && setStatus(value));
    const unlisten = listen<UpdateStatus>("update-status", (event) => setStatus(event.payload));
    return () => {
      active = false;
      void unlisten.then((stop) => stop());
    };
  }, []);
  return [status, setStatus];
}

/** Installing the waiting update: only ever started by a click of the user. */
export function useUpdateInstall() {
  const [progress, setProgress] = useState<UpdateProgress | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    const unlisten = listen<UpdateProgress>("update-progress", (event) => setProgress(event.payload));
    return () => void unlisten.then((stop) => stop());
  }, []);
  const install = useCallback(() => {
    setError(null);
    // On success the app quits and the installer starts it again: there is no answer.
    invoke("install_update").catch((reason) => {
      setProgress(null);
      setError(String(reason));
    });
  }, []);
  return { progress, error, install };
}
