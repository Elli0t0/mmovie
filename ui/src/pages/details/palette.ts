export type Palette = {
  page: string; heroFade: string; accent: string; accentText: string;
  soft: string; card: string; border: string; chip: string; glow: string;
};
/** Poster colour tints only the top gradient layer; cards stay neutral (2.5). */
export function ambientPalette(hex: string | null): Palette {
  const valid = hex && /^#[0-9a-f]{6}$/i.test(hex) ? hex : "#f2b33d";
  const n = parseInt(valid.slice(1), 16);
  const [r, g, b] = [(n >> 16) & 255, (n >> 8) & 255, n & 255].map((v) => v / 255);
  const max = Math.max(r, g, b), min = Math.min(r, g, b);
  const l0 = (max + min) / 2, d = max - min;
  let h = 0;
  if (d > 0) {
    if (max === r) h = ((g - b) / d) % 6;
    else if (max === g) h = (b - r) / d + 2;
    else h = (r - g) / d + 4;
    h *= 60; if (h < 0) h += 360;
  }
  const s0 = d === 0 ? 0 : d / (1 - Math.abs(2 * l0 - 1));
  const sat = s0 < 0.08 ? 14 : Math.min(92, Math.max(38, s0 * 130 + 18));
  const hsl = (l: number, a = 1, s = sat) => `hsla(${h.toFixed(0)}, ${s.toFixed(0)}%, ${l}%, ${a})`;
  const accentLum = 0.62 * (1 - (sat / 100) * 0.35);
  return {
    page: `radial-gradient(130% 55% at 50% -5%, ${hsl(38, 0.5)} 0%, transparent 60%), ` +
      `linear-gradient(180deg, ${hsl(24)} 0px, ${hsl(14)} 520px, var(--color-bg) 900px)`,
    heroFade: `linear-gradient(180deg, transparent 30%, ${hsl(16, 0.55)} 70%, var(--color-bg) 100%)`,
    accent: hsl(60, 1, Math.min(95, sat + 8)),
    accentText: accentLum > 0.52 && h > 35 && h < 95 ? "#141005" : "#ffffff",
    soft: hsl(72, 1, Math.min(95, sat + 5)),
    card: "rgb(255 255 255 / .04)",
    border: "rgb(255 255 255 / .08)",
    chip: "rgb(255 255 255 / .06)",
    glow: hsl(50, 0.55),
  };
}
export const parseJson = <T,>(s: string | null, fallback: T): T => {
  if (!s) return fallback;
  try { return JSON.parse(s) as T; } catch { return fallback; }
};
export const pad = (n: number) => String(n).padStart(2, "0");
