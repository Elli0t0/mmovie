import { memo, useState } from "react";
import { Link } from "react-router-dom";
import { imageSrc } from "../api/images";
import type { TitleCard } from "../api";

const unmatchedOf = (t: TitleCard) => t.match_status === "pending" || t.match_status === "not_found";

/** Poster-first card, fixed 52px meta for the virtual grid (2.3). */
export default memo(function PosterCard({ title: t, onHide }: { title: TitleCard; onHide?: (id: number) => void }) {
  const src = imageSrc(t.poster_path);
  const [brokenSrc, setBrokenSrc] = useState<string | null>(null);
  const rating = t.imdb_rating && t.imdb_rating > 0 ? t.imdb_rating : t.tmdb_rating;
  const sub = [t.year, t.runtime_min ? (t.runtime_min >= 60 ? `${Math.floor(t.runtime_min / 60)}h ${t.runtime_min % 60}m` : `${t.runtime_min}m`) : null]
    .filter(Boolean).join(" · ");
  return (
    <Link to={`/title/${t.id}`} className="poster block w-full">
      <div className="poster-frame">
        {src && src !== brokenSrc ? (
          <img src={src} alt="" decoding="async" loading="lazy" draggable={false}
            onError={() => setBrokenSrc(src)} className="absolute inset-0 size-full object-cover" />
        ) : (
          <div className="grid size-full place-items-center content-center gap-1 bg-surface-2 p-3 text-center">
            <span className="line-clamp-4 text-[13px] font-medium text-text/80">{t.title}</span>
            {unmatchedOf(t) && <span className="rounded-full bg-black/40 px-2 py-0.5 text-[10px] text-muted">Not matched</span>}
          </div>
        )}
        {rating ? <span className="rating-chip">★ {rating.toFixed(1)}</span> : null}
        {onHide && (
          <button type="button" aria-label={`Hide ${t.title}`} title="Hide"
            className="absolute bottom-1.5 right-1.5 grid size-8 place-items-center rounded-full bg-black/70 text-sm text-white"
            onClick={(e) => { e.preventDefault(); e.stopPropagation(); onHide(t.id); }}>
            ⋯
          </button>
        )}
      </div>
      <div className="poster-meta">
        <div className="poster-title">{t.title}</div>
        <div className="t-meta truncate">{sub}</div>
      </div>
    </Link>
  );
});
