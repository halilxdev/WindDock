/** The zoom of the window previews, from the theme (`--preview-zoom`; 1 = no zoom). */
export function previewZoom(node: HTMLElement): number {
  const zoom = parseFloat(getComputedStyle(node).getPropertyValue("--preview-zoom"));
  return Number.isFinite(zoom) && zoom >= 1 ? zoom : 1;
}
