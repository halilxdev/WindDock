import { invoke } from "@tauri-apps/api/core";
import { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "../ui/Button";
import { ColorInput, Field, Select } from "../ui/Field";
import { Slider } from "../ui/Slider";
import { Switch } from "../ui/Switch";
import styles from "./ThemeEditor.module.css";

/** The colour of the glass. */
const TINT = "--bar-tint";
/** Colours that follow the wallpaper or the time of day (`useAdaptiveLook`), or the theme's. */
const ADAPTIVE = "--bar-adaptive";
const ADAPTIVE_MODES = ["off", "wallpaper", "daytime"] as const;
/** `glass`: Windows blurs behind the dock; `none`: plain translucency. */
const BLUR = "--bar-blur";
/** The opacity of the glass with the blur, and without. */
const GLASS_OPACITY = "--bar-glass-opacity";
const PLAIN_OPACITY = "--bar-opacity";

/** The sizes and the opacities a theme can change here (the theme file may hold any variable). */
const NUMBERS = [
  { key: PLAIN_OPACITY, label: "opacity", min: 0, max: 1, step: 0.01, unit: "" },
  { key: GLASS_OPACITY, label: "opacity", min: 0, max: 1, step: 0.01, unit: "" },
  { key: "--bar-radius", label: "radius", min: 0, max: 40, step: 1, unit: "px" },
  { key: "--bar-height", label: "height", min: 56, max: 140, step: 1, unit: "px" },
  { key: "--bar-height-portrait", label: "heightPortrait", min: 48, max: 120, step: 1, unit: "px" },
  { key: "--icon-size", label: "iconSize", min: 24, max: 64, step: 1, unit: "px" },
  { key: "--icon-size-portrait", label: "iconSizePortrait", min: 20, max: 56, step: 1, unit: "px" },
  // 1 = no magnification, 0 = no reflection.
  { key: "--icon-hover-scale", label: "magnification", min: 1, max: 1.7, step: 0.05, unit: "" },
  { key: "--light-rim-alpha", label: "reflection", min: 0, max: 1, step: 0.05, unit: "" },
] as const;

/** Wait this long after the last change before saving (the dock follows each save). */
const SAVE_DELAY_MS = 250;

type Values = Record<string, string>;

/** A length written with `calc()` (the corners follow the height), in pixels. */
function pixels(length: string): number {
  const probe = document.createElement("div");
  probe.style.position = "absolute";
  probe.style.width = length;
  document.body.append(probe);
  const width = probe.offsetWidth;
  probe.remove();
  return width;
}

/** The look in force right now, as the variables the editor handles. */
export function currentLook(): Values {
  const style = getComputedStyle(document.documentElement);
  const values: Values = {
    [TINT]: style.getPropertyValue(TINT).trim(),
    [BLUR]: style.getPropertyValue(BLUR).trim() || "glass",
  };
  for (const { key, unit } of NUMBERS) {
    const value = style.getPropertyValue(key).trim();
    values[key] = unit === "px" && value.includes("(") ? `${pixels(value)}px` : value;
  }
  return values;
}

/** `#rrggbb` of a CSS colour written as `#rgb`, `#rrggbb`, `rgb(r g b)` or `rgba(r, g, b, a)`. */
function toHex(color: string): string {
  const long = /^#([0-9a-f]{6})$/i.exec(color);
  if (long) return `#${long[1].toLowerCase()}`;
  const short = /^#([0-9a-f])([0-9a-f])([0-9a-f])$/i.exec(color);
  if (short) return `#${short[1]}${short[1]}${short[2]}${short[2]}${short[3]}${short[3]}`.toLowerCase();
  const rgb = /^rgba?\(\s*([\d.]+)[\s,]+([\d.]+)[\s,]+([\d.]+)/i.exec(color);
  if (rgb) return `#${[1, 2, 3].map((i) => Math.round(Number(rgb[i])).toString(16).padStart(2, "0")).join("")}`;
  // Not a colour we can read (a gradient...): the picker starts on black.
  return "#000000";
}

/** `#rrggbb` -> `rgb(r g b)`. */
function toRgb(hex: string): string {
  const [r, g, b] = [1, 3, 5].map((start) => parseInt(hex.slice(start, start + 2), 16));
  return `rgb(${r} ${g} ${b})`;
}

/**
 * Edits a theme of the user: the glass colour, its opacity, the corners, the sizes. Every
 * change is saved on its own and the dock follows at once (the theme files are watched).
 */
export function ThemeEditor({ name, onDelete }: { name: string; onDelete: () => void }) {
  const { t } = useTranslation();
  const [values, setValues] = useState<Values | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [confirmDelete, setConfirmDelete] = useState(false);
  // False until the user changes something: loading the file must not save it back.
  const edited = useRef(false);

  useEffect(() => {
    edited.current = false;
    setValues(null);
    // What the file says, over what is in force (the file may not hold every variable).
    invoke<Values>("theme_variables", { name })
      .then((saved) => setValues({ ...currentLook(), ...saved }))
      .catch((err) => setError(String(err)));
  }, [name]);

  useEffect(() => {
    if (!values || !edited.current) return;
    const timer = globalThis.setTimeout(() => {
      invoke("save_theme", { name, variables: values })
        .then(() => setError(null))
        .catch((err) => setError(t("settings.editor.saveError", { error: String(err) })));
    }, SAVE_DELAY_MS);
    return () => globalThis.clearTimeout(timer);
  }, [values, name, t]);

  if (!values) return error ? <p className={styles.error}>{error}</p> : null;

  const set = (key: string, value: string) => {
    edited.current = true;
    setValues({ ...values, [key]: value });
  };

  const adaptive = ADAPTIVE_MODES.find((mode) => mode === values[ADAPTIVE]) ?? "off";

  return (
    <div className={styles.editor}>
      <Field label={t("settings.editor.colours")}>
        <Select value={adaptive} onChange={(event) => set(ADAPTIVE, event.target.value)}>
          {ADAPTIVE_MODES.map((mode) => (
            <option key={mode} value={mode}>
              {t(`settings.editor.adaptive.${mode}`)}
            </option>
          ))}
        </Select>
      </Field>
      {/* Automatic colours replace the tint: the picker would change nothing. */}
      {adaptive === "off" && (
        <Field label={t("settings.editor.tint")}>
          <ColorInput
            value={toHex(values[TINT] ?? "")}
            aria-label={t("settings.editor.tint")}
            onChange={(event) => set(TINT, toRgb(event.target.value))}
          />
        </Field>
      )}
      <Field as="div" label={t("settings.editor.blur")}>
        <Switch
          checked={values[BLUR] !== "none"}
          label={t("settings.editor.blur")}
          onChange={(on) => set(BLUR, on ? "glass" : "none")}
        />
      </Field>
      {/* One opacity slider: the one of the glass in use. */}
      {NUMBERS.filter(({ key }) => key !== (values[BLUR] === "none" ? GLASS_OPACITY : PLAIN_OPACITY)).map(({ key, label, min, max, step, unit }) => {
        const value = parseFloat(values[key] ?? "");
        return (
          <Field key={key} as="div" label={t(`settings.editor.${label}`)}>
            <div className={styles.slider}>
              <Slider
                value={Number.isFinite(value) ? value : min}
                min={min}
                max={max}
                step={step}
                label={t(`settings.editor.${label}`)}
                onChange={(next) => set(key, `${next}${unit}`)}
              />
              <span className={styles.value}>{Number.isFinite(value) ? value : ""}</span>
            </div>
          </Field>
        );
      })}
      {error && <p className={styles.error}>{error}</p>}
      <p className={styles.hint}>{t("settings.editor.autosaved")}</p>
      <div className={styles.actions}>
        <Button
          onClick={() => {
            if (!confirmDelete) setConfirmDelete(true);
            else onDelete();
          }}
        >
          {confirmDelete ? t("settings.editor.deleteConfirm") : t("settings.editor.delete")}
        </Button>
      </div>
    </div>
  );
}
