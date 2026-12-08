import type { CSSProperties } from "react";
import { useTranslation } from "react-i18next";
import { cx } from "../ui/cx";
import { useThemeVariables, type Variables } from "../ui/useThemeVariables";
import { MiniDock, useClockTime, useOpenIcons } from "./MiniDock";
import styles from "./ThemeGallery.module.css";

/** A small dock drawn with the variables of one theme, over a wallpaper. */
function Miniature({ variables, icons, time }: { variables: Variables; icons: string[]; time: string }) {
  return (
    // Its variables apply to this branch alone (`[data-theme-scope]` in tokens.css).
    <div className={styles.stage} data-theme-scope style={variables as CSSProperties} aria-hidden="true" inert>
      <MiniDock icons={icons} time={time} />
    </div>
  );
}

/** The themes, to choose by looking: one card each, with the dock it makes, then "create". */
export function ThemeGallery({
  themes,
  readOnly,
  selected,
  onSelect,
  onCreate,
}: {
  themes: string[];
  /** The shipped ones: their names are translated. */
  readOnly: string[];
  selected: string;
  onSelect: (name: string) => void;
  /** Without it (welcome screen), no "create" card, and four small themes per row. */
  onCreate?: () => void;
}) {
  const { t } = useTranslation();
  const variables = useThemeVariables(themes);
  const icons = useOpenIcons();
  const time = useClockTime();
  return (
    <div className={styles.gallery} data-compact={!onCreate || undefined}>
      {/* Only the themes are one choice among others: "create" is a button after them. */}
      <div className={styles.choices} role="radiogroup" aria-label={t("settings.theme")}>
        {themes.map((name, index) => {
          const label = name === "default" || readOnly.includes(name) ? t(`settings.themes.${name}`) : name;
          return (
            <div
              key={name}
              className={styles.card}
              data-selected={name === selected || undefined}
              style={{ "--index": index } as CSSProperties}
            >
              <Miniature variables={variables[name] ?? {}} icons={icons} time={time} />
              <span className={styles.name}>{label}</span>
              {/* Covers the card: the miniature holds buttons of its own, which cannot nest. */}
              <button
                type="button"
                role="radio"
                aria-checked={name === selected}
                aria-label={label}
                className={styles.pick}
                onClick={() => onSelect(name)}
              />
            </div>
          );
        })}
      </div>
      {onCreate && (
        <button
          type="button"
          className={cx(styles.card, styles.create)}
          style={{ "--index": themes.length } as CSSProperties}
          onClick={onCreate}
        >
          <span className={styles.plus} aria-hidden="true">
            +
          </span>
          {t("settings.themeCreate")}
        </button>
      )}
    </div>
  );
}
