import type { ReactNode } from "react";
import styles from "./Card.module.css";

/** A bordered block that groups related controls. */
export function Card({ children }: { children: ReactNode }) {
  return <div className={styles.card}>{children}</div>;
}
