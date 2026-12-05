import type { ButtonHTMLAttributes } from "react";
import { cx } from "./cx";
import styles from "./Button.module.css";

type Props = ButtonHTMLAttributes<HTMLButtonElement> & {
  /** `primary` is filled (the main action of a panel); `secondary` is outlined. */
  variant?: "primary" | "secondary";
  /** `small` is compact: square around one glyph (arrows, close), padded around a short word. */
  size?: "small";
};

/** Text button. */
export function Button({ variant = "secondary", size, className, type = "button", ...rest }: Props) {
  return (
    <button {...rest} type={type} className={cx(styles.button, className)} data-variant={variant} data-size={size} />
  );
}
