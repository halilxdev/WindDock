import { useBarContext } from "./useBarContext";
import styles from "./Bar.module.css";

/**
 * The taskbar of one monitor. Each element is a neutral placeholder until its real
 * content exists (windows: step 3, start button and clock: step 4).
 */
export function Bar() {
  const context = useBarContext();

  return (
    <div
      className={styles.bar}
      data-orientation={context?.orientation}
      data-position={context?.position}
    >
      {context?.elements.map((element) => (
        <div key={element} className={styles.slot} data-element={element} />
      ))}
    </div>
  );
}
