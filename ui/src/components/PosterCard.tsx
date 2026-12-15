import { useEffect, useState } from "react";
import { Link } from "react-router-dom";
import { imageUrl, type Title } from "../api";

function fmtRuntime(m: number) {
  return m >= 60 ? `${Math.floor(m / 60)}h ${m % 60}m` : `${m}m`;
}

export default function PosterCard({ title }: { title: Title }) {
  const [src, setSrc] = useState<string | null>(null);
  const [brokenSrc, setBrokenSrc] = useState<string | null>(null);
  useEffect(() => {
    let live = true;
    imageUrl(title.poster_path).then((u) => {
      if (live) setSrc(u);
    });
    return () => {
      live = false;
    };
  }, [title.poster_path]);

  const meta = [title.year, title.runtime_min ? fmtRuntime(title.runtime_min) : null]
    .filter(Boolean)
    .join(" \u00b7 ");
  const unmatched = title.match_status === "pending" || title.match_status === "not_found";

  return (
    <Link
      to={`/title/${title.id}`}
      className="block w-full rounded-card border border-border bg-surface/40 p-1.5"
    >
      <div className="relative aspect-[2/3] overflow-hidden rounded-[6px] bg-surface">
        {src && src !== brokenSrc ? (
          <img
            src={src}
            alt=""
            loading="lazy"
            onError={() => setBrokenSrc(src)}
            className="h-full w-full object-cover"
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
            {title.match_status === "pending" ? "\u2026" : "?"}
          </span>
        )}
      </div>
      <div className="mt-1.5 line-clamp-2 min-h-8 text-[12px] font-medium leading-tight">
        {title.title}
      </div>
      <div className="flex items-center justify-between text-[11px] text-muted">
        <span>{meta}</span>
        {title.tmdb_rating ? (
          <span className="text-gold">\u2605 {title.tmdb_rating.toFixed(1)}</span>
        ) : null}
      </div>
    </Link>
  );
}
