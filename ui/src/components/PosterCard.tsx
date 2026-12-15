import { memo, useState } from "react";
import { Link } from "react-router-dom";
import type { TitleCard } from "../api";
import { imageSrc } from "../api/images";

function fmtRuntime(m: number) {
  return m >= 60 ? `${Math.floor(m / 60)}h ${m % 60}m` : `${m}m`;
}

/**
 * Fixed-height card (Phase 1.4): 2:3 poster + exactly 52px meta, so the
 * virtual grid row estimate is exact. Memoized; image URL is synchronous.
 */
export default memo(function PosterCard({ title }: { title: TitleCard }) {
  const src = imageSrc(title.poster_path);
  const [brokenSrc, setBrokenSrc] = useState<string | null>(null);
  const meta = [title.year, title.runtime_min ? fmtRuntime(title.runtime_min) : null]
    .filter(Boolean)
    .join(" · ");
  const unmatched = title.match_status === "pending" || title.match_status === "not_found";

  return (
    <Link to={`/title/${title.id}`} className="block w-full">
      <div className="relative aspect-[2/3] overflow-hidden rounded-card bg-surface">
        {src && src !== brokenSrc ? (
          <img
            src={src}
            alt=""
            loading="lazy"
            decoding="async"
            draggable={false}
            onError={() => setBrokenSrc(src)}
            className="absolute inset-0 h-full w-full object-cover"
          />
        ) : (
          <div className="flex h-full items-center justify-center p-2 text-center text-xs text-muted">
            {title.title}
          </div>
        )}
        {title.imdb_rating != null && title.imdb_rating > 0 && (
          <span className="absolute bottom-1 left-1 rounded bg-[#f5c518] px-1.5 py-0.5 text-[10px] font-bold leading-none text-black">
            IMDb {title.imdb_rating.toFixed(1)}
          </span>
        )}
        {unmatched && (
          <span className="absolute right-1 top-1 rounded bg-surface-2 px-1.5 py-0.5 text-[10px] text-muted">
            {title.match_status === "pending" ? "…" : "?"}
          </span>
        )}
      </div>
      <div className="h-[52px] overflow-hidden pt-1.5">
        <div className="line-clamp-2 text-[12px] font-medium leading-tight">{title.title}</div>
        <div className="flex items-center justify-between text-[11px] leading-4 text-muted">
          <span className="truncate">{meta}</span>
          {title.tmdb_rating ? (
            <span className="shrink-0 text-gold">★ {title.tmdb_rating.toFixed(1)}</span>
          ) : null}
        </div>
      </div>
    </Link>
  );
});
