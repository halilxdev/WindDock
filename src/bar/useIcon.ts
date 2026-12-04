import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

// One request per icon key for the whole session, shared by every button.
const requests = new Map<string, Promise<string | null>>();

function fetchIcon(key: string): Promise<string | null> {
  let request = requests.get(key);
  if (!request) {
    request = invoke<string | null>("get_icon", { key });
    requests.set(key, request);
  }
  return request;
}

/** Data URL of the icon for `key`, or null while loading or when there is none. */
export function useIcon(key: string): string | null {
  const [icon, setIcon] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    fetchIcon(key).then((url) => {
      if (!cancelled) setIcon(url);
    });
    return () => {
      cancelled = true;
    };
  }, [key]);

  return icon;
}
