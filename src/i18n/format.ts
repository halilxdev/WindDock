import i18n from "./index";

/** A percentage (0 to 100) the way the language writes it: "82%", "82 %". */
export function percent(value: number): string {
  return new Intl.NumberFormat(i18n.language, { style: "percent" }).format(value / 100);
}
