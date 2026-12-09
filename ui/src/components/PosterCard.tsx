import { useEffect, useState } from "react";
import { Link } from "react-router-dom";
import { imageUrl, type Title } from "../api";

export default function PosterCard({ title }: { title: Title }) {
  const [src, setSrc] = useState<string | null>(null);
  useEffect(() => {
    let live = true;
    imageUrl(title.poster_path).then((u) => {
      if (live) setSrc(u);
    });
    return () => {
      live = false;
    };
  }, [title.poster_path]);

  return (
    <Link to={`/title/${title.id}`} className="block w-full">
      <div className="aspect-[2/3] overflow-hidden rounded-card bg-surface">
        {src ? (
          <img src={src} alt={title.title} className="h-full w-full object-cover" />
        ) : (
          <div className="flex h-full items-center justify-center p-3 text-center text-sm text-muted">
            {title.title}
          </div>
        )}
      </div>
      <div className="mt-2 truncate text-sm text-text">{title.title}</div>
      <div className="text-xs text-muted">
        {title.year ?? ""}
        {title.tmdb_rating ? ` · ★ ${title.tmdb_rating.toFixed(1)}` : ""}
      </div>
    </Link>
  );
}
