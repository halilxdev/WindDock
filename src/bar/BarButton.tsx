import type { ButtonHTMLAttributes, ReactNode } from "react";
import styles from "./BarButton.module.css";

interface Props extends ButtonHTMLAttributes<HTMLButtonElement> {
  /** Accessible name, also shown as the tooltip. */
  label: string;
  children: ReactNode;
  /** Adds a visible text next to the icon (e.g. the search pill). */
  wide?: boolean;
}

/** A glass button of the dock: icon (and optional text), hover and press feedback. */
export function BarButton({ label, children, wide, ...rest }: Props) {
  return (
    <button
      type="button"
      className={styles.button}
      data-wide={wide || undefined}
      aria-label={label}
      title={label}
      {...rest}
    >
      {children}
    </button>
  );
}
