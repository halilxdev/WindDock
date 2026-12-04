import styles from "./Bar.module.css";

/** The taskbar itself. Content (start button, windows, clock) comes in later steps. */
export function Bar() {
  return <div className={styles.bar} />;
}
