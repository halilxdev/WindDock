import type { CSSProperties, InputHTMLAttributes } from "react";
import { cx } from "./cx";
import styles from "./Slider.module.css";

type Props = Omit<InputHTMLAttributes<HTMLInputElement>, "type" | "value" | "onChange" | "min" | "max"> & {
  value: number;
  min?: number;
  max?: number;
  /** Accessible name (a slider has no visible text). */
  label: string;
  onChange: (value: number) => void;
};

/** Horizontal slider: a filled track and a round thumb. */
export function Slider({ value, min = 0, max = 100, label, onChange, className, ...rest }: Props) {
  const fill = max > min ? ((value - min) / (max - min)) * 100 : 0;
  return (
    <input
      {...rest}
      className={cx(styles.slider, className)}
      type="range"
      min={min}
      max={max}
      value={value}
      style={{ "--fill": `${fill}%` } as CSSProperties}
      aria-label={label}
      onChange={(event) => onChange(Number(event.target.value))}
    />
  );
}
