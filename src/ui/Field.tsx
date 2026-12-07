import type { InputHTMLAttributes, ReactNode, SelectHTMLAttributes } from "react";
import { cx } from "./cx";
import styles from "./Field.module.css";

/** A row of a form: the label on the left (with a quieter `hint` under it), its control on
 *  the right. */
export function Field({
  label,
  hint,
  children,
  as: Tag = "label",
}: {
  label: string;
  hint?: ReactNode;
  children: ReactNode;
  as?: "label" | "div";
}) {
  return (
    <Tag className={styles.field}>
      {hint ? (
        <span className={styles.labels}>
          <span>{label}</span>
          <span className={styles.hint}>{hint}</span>
        </span>
      ) : (
        <span>{label}</span>
      )}
      {children}
    </Tag>
  );
}

/** Drop-down list. */
export function Select({ className, ...rest }: SelectHTMLAttributes<HTMLSelectElement>) {
  return <select {...rest} className={cx(styles.control, styles.select, className)} />;
}

/** Number field (the bounds are the caller's job). */
export function NumberInput({ className, ...rest }: Omit<InputHTMLAttributes<HTMLInputElement>, "type">) {
  return <input {...rest} className={cx(styles.control, className)} type="number" />;
}

/** Colour picker (the value is a `#rrggbb` string). */
export function ColorInput({ className, ...rest }: Omit<InputHTMLAttributes<HTMLInputElement>, "type">) {
  return <input {...rest} className={cx(styles.color, className)} type="color" />;
}

/** Single-line text field of a panel (a password, a search). */
export function TextInput({ className, ...rest }: InputHTMLAttributes<HTMLInputElement>) {
  return <input {...rest} className={cx(styles.text, className)} />;
}
