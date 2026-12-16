import type { Title } from "../../api";

/** Centered title under the backdrop on phones, left-aligned on desktop
 * (where the poster aside sits next to it). */
export default function TitleBlock({ t }: { t: Title }) {
  return (
    <div className="min-w-0 text-center lg:text-left">
      {t.tagline && <p className="t-eyebrow break-words">{t.tagline}</p>}
      <h1 className="t-title break-words [overflow-wrap:anywhere]">{t.title}</h1>
    </div>
  );
}

/** Plain meta line, genres and rating chips (no cards, no genre pills). */
export function MetaBlock({ t, genres }: { t: Title; genres: string[] }) {
  const meta = [t.year, t.runtime_min ? `${t.runtime_min} min` : null]
    .filter(Boolean).join(" · ");
  const hasImdb = t.imdb_rating != null && t.imdb_rating > 0;
  return (
    <div>
      {meta && <p className="text-sm text-muted">{meta}</p>}
      {genres.length > 0 && (
        <p className="mt-1 text-sm text-muted">{genres.join(" · ")}</p>
      )}
      {(hasImdb || t.tmdb_rating != null) && (
        <div className="mt-3 flex flex-wrap gap-2">
          {hasImdb && (
            <span className="rounded-full bg-imdb px-3 py-1.5 text-[13px] font-bold leading-none text-black">
              IMDb {t.imdb_rating!.toFixed(1)}/10
            </span>
          )}
          {t.tmdb_rating != null && (
            <span className="rounded-full bg-white/[.06] px-3 py-1.5 text-[13px] font-semibold leading-none">
              TMDB {t.tmdb_rating.toFixed(1)}/10
            </span>
          )}
        </div>
      )}
    </div>
  );
}
