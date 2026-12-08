import styles from "./Segmented.module.css";

/** A row of choices of which one is on, e.g. which screen a page is about. */
export function Segmented<T extends string>({
  label,
  options,
  value,
  onChange,
}: {
  /** What the choice is about, for screen readers. */
  label: string;
  options: { value: T; label: string }[];
  value: T;
  onChange: (value: T) => void;
}) {
  return (
    <div className={styles.segmented} role="radiogroup" aria-label={label}>
      {options.map((option) => (
        <button
          key={option.value}
          type="button"
          role="radio"
          aria-checked={value === option.value}
          className={styles.option}
          onClick={() => onChange(option.value)}
        >
          {option.label}
        </button>
      ))}
    </div>
  );
}
