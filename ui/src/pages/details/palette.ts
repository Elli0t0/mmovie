/** Poster colour is opt-in and clamped so it can never get loud (B3).
 * Everything else on Details uses neutral tokens + the global accent. */
export type Palette = { glow: string | null };
export const NEUTRAL = {
  card: "rgb(255 255 255 / .04)",
  border: "var(--color-border)",
  chip: "rgb(255 255 255 / .06)",
  soft: "var(--color-muted)",
};
export type GlowMode = "off" | "subtle";

function hueOf(hex: string): number {
  const n = parseInt(hex.slice(1), 16);
  const [r, g, b] = [(n >> 16) & 255, (n >> 8) & 255, n & 255].map((v) => v / 255);
  const max = Math.max(r, g, b), min = Math.min(r, g, b), d = max - min;
  if (d === 0) return 0;
  let h = max === r ? ((g - b) / d) % 6 : max === g ? (b - r) / d + 2 : (r - g) / d + 4;
  h *= 60;
  return h < 0 ? h + 360 : h;
}

export function glowFor(hex: string | null, mode: GlowMode): string | null {
  if (mode === "off" || !hex || !/^#[0-9a-f]{6}$/i.test(hex)) return null;
  const c = `hsl(${hueOf(hex).toFixed(0)} 32% 34% / .22)`;
  return `radial-gradient(90% 46% at 22% 0%, ${c} 0%, transparent 72%)`;
}
export const parseJson = <T,>(s: string | null, fallback: T): T => {
  if (!s) return fallback;
  try { return JSON.parse(s) as T; } catch { return fallback; }
};
export const pad = (n: number) => String(n).padStart(2, "0");

import type { EpisodeRow } from "../../api";

/** Next unwatched playable regular episode (never Specials). */
export const findNextUp = (eps: EpisodeRow[]): EpisodeRow | undefined =>
  eps.find((e) => e.season > 0 && e.file_id != null && !e.is_watched);

/** What the Play button should open: next-up, else first regular, else anything. */
export const findPrimary = (eps: EpisodeRow[]): EpisodeRow | undefined =>
  findNextUp(eps)
  ?? eps.find((e) => e.season > 0 && e.file_id != null)
  ?? eps.find((e) => e.file_id != null);

/** Seasons ascending, Specials (0) last. */
export const orderedSeasons = (eps: EpisodeRow[]): number[] =>
  [...new Set(eps.map((e) => e.season))].sort((a, b) => (a || 1e9) - (b || 1e9));
