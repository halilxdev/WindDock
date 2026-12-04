import styles from "./DockTarget.module.css";

/**
 * The frame that marks the place the dock takes when it is centred. Its window is placed and
 * shown by `dock_target.rs` while the dock is dragged; this page only draws the outline.
 */
export function DockTarget() {
  return <div className={styles.frame} />;
}
