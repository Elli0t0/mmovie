import type { Title } from "../../api";

const fmtRuntime = (m: number) => (m >= 60 ? `${Math.floor(m / 60)}h ${m % 60}m` : `${m}m`);

export default function TitleBlock({ t, genres }: { t: Title; genres: string[] }) {
  return (
    <div className="min-w-0">
      {t.tagline && <p className="t-eyebrow break-words">{t.tagline}</p>}
      <h1 className="t-title break-words [overflow-wrap:anywhere]">{t.title}</h1>
      <p className="t-meta mt-1">
        {[t.year, t.runtime_min ? fmtRuntime(t.runtime_min) : null].filter(Boolean).join(" · ")}
      </p>
      {((t.imdb_rating != null && t.imdb_rating > 0) || t.tmdb_rating != null) && (
        <div className="mt-2 flex flex-wrap gap-1.5">
          {t.imdb_rating != null && t.imdb_rating > 0 && (
            <span className="rounded-md bg-imdb px-2 py-1 text-xs font-bold leading-none text-black">IMDb ★ {t.imdb_rating.toFixed(1)}</span>
          )}
          {t.tmdb_rating != null && (
            <span className="rounded-md bg-white/[.06] px-2 py-1 text-xs font-semibold leading-none">
              TMDB ★ {t.tmdb_rating.toFixed(1)}
            </span>
          )}
        </div>
      )}
      {genres.length > 0 && (
        <div className="mt-2 flex flex-wrap gap-1.5">
          {genres.slice(0, 3).map((g) => (
            <span key={g} className="rounded-full bg-white/[.06] px-2.5 py-1 text-xs">{g}</span>
          ))}
        </div>
      )}
    </div>
  );
}
