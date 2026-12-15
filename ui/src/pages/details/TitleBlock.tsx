import type { Title } from "../../api";
import type { Palette } from "./palette";

export default function TitleBlock({ t, genres, pal }: { t: Title; genres: string[]; pal: Palette }) {
  const chipStyle = { backgroundColor: pal.chip, borderColor: pal.border };
  return (
    <div className="min-w-0">
      {t.tagline && <p className="break-words text-[10px] uppercase leading-relaxed tracking-[0.22em]" style={{ color: pal.soft }}>{t.tagline}</p>}
      <h1 className="t-display break-words [overflow-wrap:anywhere]">{t.title}</h1>
      <p className="t-meta mt-1">{[t.year, t.runtime_min ? `${t.runtime_min} min` : null].filter(Boolean).join(" | ")}</p>
      {((t.imdb_rating != null && t.imdb_rating > 0) || t.tmdb_rating != null) && (
        <div className="mt-2 flex flex-wrap gap-1.5">
          {t.imdb_rating != null && t.imdb_rating > 0 && (
            <span className="rounded-md bg-imdb px-2 py-1 text-xs font-bold leading-none text-black">IMDb ★ {t.imdb_rating.toFixed(1)}</span>
          )}
          {t.tmdb_rating != null && (
            <span className="rounded-md border px-2 py-1 text-xs font-semibold leading-none" style={{ ...chipStyle, color: pal.soft }}>
              TMDB ★ {t.tmdb_rating.toFixed(1)}
            </span>
          )}
        </div>
      )}
      {genres.length > 0 && (
        <div className="mt-2 flex flex-wrap gap-1.5">
          {genres.map((g) => <span key={g} className="rounded-full border px-3 py-1 text-xs" style={chipStyle}>{g}</span>)}
        </div>
      )}
    </div>
  );
}
