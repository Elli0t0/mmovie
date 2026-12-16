export const BG_RGB = "11 11 13"; // = --color-bg in index.css
/** Smoothstep-eased fade from transparent to the page colour: no banding, no seam. */
export function scrim(dir: "to bottom" | "to top" | "to right" = "to bottom", steps = 10): string {
  const stops = Array.from({ length: steps + 1 }, (_, i) => {
    const t = i / steps, a = t * t * (3 - 2 * t);
    return `rgb(${BG_RGB} / ${a.toFixed(3)}) ${Math.round(t * 100)}%`;
  });
  return `linear-gradient(${dir}, ${stops.join(", ")})`;
}
