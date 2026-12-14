import { useEffect, useState, type ReactNode } from "react";
import { useQuery } from "@tanstack/react-query";
import { Link } from "react-router-dom";
import { api, imageUrl, type ContinueItem, type Title } from "../api";
import PosterCard from "../components/PosterCard";
import SectionHeader from "../components/SectionHeader";
import { PlayIcon } from "../components/icons";
import { usePlayer } from "../hooks/usePlayer";

export default function Home() {
  const libraries = useQuery({
    queryKey: ["libraries"],
    queryFn: api.listLibraries,
  });
  const cont = useQuery({
    queryKey: ["continue"],
    queryFn: api.continueWatching,
  });
  const movies = useQuery({
    queryKey: ["titles", "recent", "movie"],
    queryFn: () => api.listTitles({ kind: "movie", sort: "added", limit: 20 }),
  });
  const series = useQuery({
    queryKey: ["titles", "recent", "series"],
    queryFn: () => api.listTitles({ kind: "series", sort: "added", limit: 20 }),
  });
  const favorites = useQuery({
    queryKey: ["titles", "favorites"],
    queryFn: () => api.listTitles({ favorite: true, sort: "added", limit: 20 }),
  });

  const noLibraries = libraries.data != null && libraries.data.length === 0;
  const loading =
    cont.isLoading || movies.isLoading || series.isLoading || favorites.isLoading;
  const allEmpty =
    !loading &&
    (cont.data?.length ?? 0) === 0 &&
    (movies.data?.length ?? 0) === 0 &&
    (series.data?.length ?? 0) === 0 &&
    (favorites.data?.length ?? 0) === 0;

  return (
    <div className="ambient-home min-h-full py-4">
      <h1 className="page-title px-4 pb-4">Home</h1>

      {noLibraries ? (
        <div className="px-4 pt-10 text-center">
          <p className="mb-4 text-sm text-muted">
            Nothing here yet. Add a library folder and scan it to see your
            movies and series.
          </p>
          <Link
            to="/settings"
            className="inline-flex min-h-11 items-center rounded-panel bg-accent px-5 text-sm font-medium text-white"
          >
            Add a folder in Settings
          </Link>
        </div>
      ) : (
        <>
          {loading && <p className="px-4 text-sm text-muted">Loading…</p>}
          {allEmpty && (
            <p className="px-4 text-sm text-muted">
              No titles yet. Scan a library folder in Settings.
            </p>
          )}

          {(cont.data?.length ?? 0) > 0 && (
            <Row title="Continue Watching" count={cont.data!.length}>
              {cont.data!.map((c) => (
                <ContinueCard key={c.file_id} item={c} />
              ))}
            </Row>
          )}
          <PosterRow
            title="Recently Added Movies"
            to="/library?kind=movie&sort=added"
            items={movies.data}
          />
          <PosterRow
            title="Recently Added Series"
            to="/library?kind=series&sort=added"
            items={series.data}
          />
          <PosterRow
            title="Favorites"
            to="/library?fav=1"
            items={favorites.data}
          />
        </>
      )}
    </div>
  );
}

function Row({
  title,
  count,
  to,
  children,
}: {
  title: string;
  count?: number;
  to?: string;
  children: ReactNode;
}) {
  return (
    <section className="mb-6">
      <SectionHeader title={title} count={count} to={to} />
      <div className="flex gap-3 overflow-x-auto px-4 pb-1">{children}</div>
    </section>
  );
}

function PosterRow({
  title,
  to,
  items,
}: {
  title: string;
  to: string;
  items: Title[] | undefined;
}) {
  if (!items || items.length === 0) return null;
  return (
    <Row title={title} count={items.length} to={to}>
      {items.map((t) => (
        <div key={t.id} className="w-28 shrink-0 sm:w-36">
          <PosterCard title={t} />
        </div>
      ))}
    </Row>
  );
}

const pad = (n: number) => String(n).padStart(2, "0");

function fmtLeft(seconds: number): string {
  const m = Math.round(seconds / 60);
  if (m < 60) return `${m}m`;
  return `${Math.floor(m / 60)}h ${m % 60}m`;
}

function ContinueCard({ item }: { item: ContinueItem }) {
  const play = usePlayer();
  const [img, setImg] = useState<string | null>(null);
  useEffect(() => {
    let live = true;
    imageUrl(item.backdrop_path ?? item.poster_path).then((u) => {
      if (live) setImg(u);
    });
    return () => {
      live = false;
    };
  }, [item.backdrop_path, item.poster_path]);
  const pct =
    item.duration_seconds > 0
      ? Math.min(100, (item.progress_seconds / item.duration_seconds) * 100)
      : 0;
  const left = Math.max(0, item.duration_seconds - item.progress_seconds);
  return (
    <div className="w-64 shrink-0">
      <button
        aria-label={`Play ${item.title}`}
        onClick={() => play(item.file_id, item.progress_seconds)}
        className="relative block aspect-video w-full overflow-hidden rounded-card border border-border bg-surface"
      >
        {img && <img src={img} alt="" className="h-full w-full object-cover" />}
        <span className="absolute inset-0 grid place-items-center bg-black/25">
          <PlayIcon className="size-9 text-white" />
        </span>
        {pct > 0 && (
          <span className="absolute inset-x-0 bottom-0 h-1 bg-surface-2">
            <span className="block h-full bg-gold" style={{ width: `${pct}%` }} />
          </span>
        )}
      </button>
      <div className="mt-1.5 flex items-baseline justify-between text-xs">
        <Link to={`/title/${item.title_id}`} className="min-w-0 truncate">
          {item.title}
          {item.season != null &&
            item.episode != null &&
            ` · S${pad(item.season)}E${pad(item.episode)}`}
        </Link>
        {left > 0 && item.duration_seconds > 0 && (
          <span className="shrink-0 pl-2 text-muted">{fmtLeft(left)} left</span>
        )}
      </div>
    </div>
  );
}
