import { useEffect, useRef, useState } from "react";
import { useIcon } from "../bar/useIcon";
import styles from "./Popup.module.css";

/** Loads its icon only once it scrolls into view: a long list must not ask for every icon. */
function Loaded({ iconKey }: { iconKey: string }) {
  const icon = useIcon(iconKey);
  return icon ? <img className={styles.rowIcon} src={icon} alt="" draggable={false} /> : null;
}

export function LazyIcon({ iconKey }: { iconKey: string }) {
  const holder = useRef<HTMLSpanElement>(null);
  const [visible, setVisible] = useState(false);

  useEffect(() => {
    const node = holder.current;
    if (!node) return;
    const observer = new IntersectionObserver(
      (entries) => {
        if (entries.some((entry) => entry.isIntersecting)) {
          setVisible(true);
          observer.disconnect();
        }
      },
      { rootMargin: "120px" },
    );
    observer.observe(node);
    return () => observer.disconnect();
  }, []);

  return (
    <span ref={holder} className={styles.iconSlot}>
      {visible && <Loaded iconKey={iconKey} />}
    </span>
  );
}
