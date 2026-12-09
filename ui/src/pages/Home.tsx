import { useEffect, useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { Link } from "react-router-dom";
import { api, api3, imageUrl } from "../api";
import PosterCard from "../components/PosterCard";

export default function Home() {
  const cont = useQuery({
    queryKey: ["continue"],
    queryFn: api3.continueWatching,
  });
  const { data, isLoading } = useQuery({
    queryKey: ["titles", "recent"],
    queryFn: () => api.listTitles({ sort: "added", limit: 30 }),
  });
  return (
    <div className="p-6">
      {(cont.data?.length ?? 0) > 0 && (
        <>
          <h2 className="mb-3 font-medium">Continue Watching</h2>
          <div className="mb-8 flex gap-4 overflow-x-auto pb-2">
            {cont.data!.map((c) => (
              <ContinueCard key={c.file_id} item={c} />
            ))}
          </div>
        </>
      )}
      <h1 className="mb-4 text-xl font-semibold">Recently Added</h1>
      {isLoading && <p className="text-muted">Loading…</p>}
      {data && data.length === 0 && (
        <p className="text-muted">
          Nothing here yet. Add a library folder in Settings and scan it.
        </p>
      )}
      <div className="flex gap-4 overflow-x-auto pb-2">
        {data?.map((t) => (
          <div key={t.id} className="w-36 shrink-0">
            <PosterCard title={t} />
          </div>
        ))}
      </div>
    </div>
  );
}

function ContinueCard({ item }: { item: import("../api").ContinueItem }) {
  const [img, setImg] = useState<string | null>(null);
  useEffect(() => {
    imageUrl(item.backdrop_path ?? item.poster_path).then(setImg);
  }, [item.backdrop_path, item.poster_path]);
  const pct =
    item.duration_seconds > 0
      ? Math.min(100, (item.progress_seconds / item.duration_seconds) * 100)
      : 0;
  return (
    <div className="w-64 shrink-0">
      <button
        className="relative block aspect-video w-full overflow-hidden rounded-card bg-surface text-left"
        onClick={() => api3.playFile(item.file_id)}
      >
        {img && <img src={img} alt="" className="h-full w-full object-cover" />}
        <span className="absolute inset-0 flex items-center justify-center text-3xl">▶</span>
        {pct > 0 && (
          <span
            className="absolute bottom-0 left-0 h-1 bg-accent"
            style={{ width: `${pct}%` }}
          />
        )}
      </button>
      <Link to={`/title/${item.title_id}`} className="mt-1 block truncate text-sm">
        {item.title}
        {item.season != null &&
          ` S${String(item.season).padStart(2, "0")}E${String(item.episode).padStart(2, "0")}`}
      </Link>
    </div>
  );
}
