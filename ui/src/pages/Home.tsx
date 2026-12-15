import { useEffect, useMemo, useRef, useState, type ReactNode, type TouchEvent } from "react";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { Link } from "react-router-dom";
import { api, type ContinueItem, type TitleCard } from "../api";
import { imageSrc, thumbOf } from "../api/images";
import AmbientLayer from "../components/AmbientLayer";
import EmptyState from "../components/EmptyState";
import PosterCard from "../components/PosterCard";
import RandomPick from "../components/RandomPick";
import ScoreRing from "../components/ScoreRing";
import SectionHeader from "../components/SectionHeader";
import Sheet from "../components/Sheet";
import { PlayIcon } from "../components/icons";
import { toast } from "../components/toast";
import { usePlayer } from "../hooks/usePlayer";

const pad = (n: number) => String(n).padStart(2, "0");
const fmtRuntime = (m: number) => (m >= 60 ? `${Math.floor(m / 60)}h ${m % 60}m` : `${m}m`);
const fmtLeft = (s: number) => fmtRuntime(Math.round(s / 60));
const genresOf = (genres: string | null | undefined): string[] => {
  try { const g = JSON.parse(genres ?? "[]"); return Array.isArray(g) ? g : []; } catch { return []; }
};

export default function Home() {
  const libraries = useQuery({ queryKey: ["libraries"], queryFn: api.listLibraries });
  const cont = useQuery({ queryKey: ["continue"], queryFn: api.continueWatching });
  // One slim call instead of five full-Title queries (P2).
  const feed = useQuery({ queryKey: ["home"], queryFn: api.homeFeed });
  const f = feed.data;

  const heroPicks = useMemo(() => {
    const picks = [...(f?.hero ?? [])];
    // Keep the continue-watching title first when it's in the feed.
    const first = cont.data?.[0];
    if (first) {
      const i = picks.findIndex((t) => t.id === first.title_id);
      if (i > 0) picks.unshift(picks.splice(i, 1)[0]);
    }
    return picks;
  }, [cont.data, f]);

  const hasTitles = Boolean(
    f && (f.recent_movies.length || f.recent_series.length || f.mosaic.length),
  );
  const noLibraries = libraries.data != null && libraries.data.length === 0;
  const loading = cont.isLoading || feed.isLoading;
  if (noLibraries) return (
    <div className="relative min-h-full">
      <AmbientLayer kind="home" />
      <div className="container-page relative py-4">
        <h1 className="page-title gutter pb-4">Home</h1>
        <EmptyState title="Nothing here yet" body="Add a library folder and scan it to see your movies and series." action={{ label: "Add a folder in Settings", to: "/settings" }} />
      </div>
    </div>
  );
  return (
    <div className="relative min-h-full">
      <AmbientLayer kind="home" />
      <div className="relative pb-4">
        {heroPicks.length > 0 ? <Hero picks={heroPicks} cont={cont.data ?? []} /> : <h1 className="page-title gutter py-4">Home</h1>}
        <div className="container-page">
        {loading && <p className="gutter pt-4 text-sm text-muted">Loading…</p>}
        {!loading && !hasTitles && <EmptyState title="No titles yet" body="Scan a library folder in Settings." action={{ label: "Settings", to: "/settings" }} />}
        {hasTitles && <RandomPick />}
        {(cont.data?.length ?? 0) > 0 && (
          <div className="pt-5"><Row title="Continue Watching" count={cont.data!.length}>
            {cont.data!.map((c) => <ContinueCard key={c.file_id} item={c} />)}
          </Row></div>
        )}
        {f && f.mosaic.length > 0 && <Mosaic items={f.mosaic} />}
        {f?.film_of_day && <FilmOfDay title={f.film_of_day} />}
        <PosterRow title="Recently Added Movies" to="/library?kind=movie&sort=added" items={f?.recent_movies} />
        <PosterRow title="Recently Added Series" to="/library?kind=series&sort=added" items={f?.recent_series} />
        <PosterRow title="Favorites" to="/library?fav=1" items={f?.favorites} />
        {f && f.on_this_day.length > 0 && <PosterRow title="On This Day" to="/library" items={f.on_this_day} />}
        </div>
      </div>
    </div>
  );
}

function Hero({ picks, cont }: { picks: TitleCard[]; cont: ContinueItem[] }) {
  const [idx, setIdx] = useState(0);
  const [paused, setPaused] = useState(false);
  const [listOpen, setListOpen] = useState(false);
  const touchX = useRef<number | null>(null);
  const play = usePlayer();
  const qc = useQueryClient();
  const cur = idx % picks.length;
  const pick = picks[cur];
  const backdrop = imageSrc(pick.backdrop_path);
  const poster = imageSrc(pick.poster_path);
  const collections = useQuery({ queryKey: ["collections"], queryFn: api.listCollections, enabled: listOpen });
  const details = useQuery({ queryKey: ["details", pick.id], queryFn: () => api.getDetails(pick.id) });

  useEffect(() => {
    if (paused || picks.length < 2) return;
    const t = setInterval(() => { if (!document.hidden) setIdx((i) => (i + 1) % picks.length); }, 8000);
    return () => clearInterval(t);
  }, [paused, picks.length]);

  const onTouchStart = (e: TouchEvent) => { touchX.current = e.touches[0].clientX; setPaused(true); };
  const onTouchEnd = (e: TouchEvent) => {
    const x = touchX.current; touchX.current = null;
    setTimeout(() => setPaused(false), 4000);
    if (x == null) return;
    const dx = e.changedTouches[0].clientX - x;
    if (Math.abs(dx) > 40) setIdx((i) => (i + (dx < 0 ? 1 : -1) + picks.length) % picks.length);
  };
  const onPlay = async () => {
    const c = cont.find((x) => x.title_id === pick.id);
    if (c) { play(c.file_id, c.progress_seconds); return; }
    const d = await api.getDetails(pick.id).catch(() => null);
    const ep = d?.episodes.find((e) => e.file_id != null && !e.is_watched) ?? d?.episodes.find((e) => e.file_id != null);
    const fileId = d?.file_id ?? ep?.file_id;
    if (fileId != null) play(fileId, d?.file_id != null ? d.progress_seconds : (ep?.progress_seconds ?? 0));
    else toast.error("No playable file for this title");
  };
  return (
    <section className="relative h-[clamp(380px,56dvh,640px)] overflow-hidden" onTouchStart={onTouchStart} onTouchEnd={onTouchEnd}>
      {backdrop && <img src={backdrop} alt="" decoding="async" className="absolute inset-0 h-full w-full object-cover object-[center_20%]" />}
      <div className="absolute inset-0 bg-gradient-to-t from-bg via-bg/70 to-transparent" />
      {pick.tmdb_rating != null && !(pick.imdb_rating != null && pick.imdb_rating > 0) && (
        <div className="absolute right-4 top-4"><ScoreRing value={pick.tmdb_rating} /></div>
      )}
      <div className="container-page gutter absolute inset-x-0 bottom-0 space-y-3 pb-4">
        <div className="flex items-end gap-3">
          {poster && <img src={poster} alt="" decoding="async" className="hidden aspect-[2/3] w-16 shrink-0 rounded-card border border-border object-cover min-[380px]:block" />}
          <div className="min-w-0">
            {pick.tagline && <p className="truncate text-[10px] uppercase tracking-[0.3em] text-muted">{pick.tagline}</p>}
            <h1 className="t-display break-words">{pick.title}</h1>
            <p className="text-xs text-muted">{[pick.year, pick.runtime_min ? fmtRuntime(pick.runtime_min) : null].filter(Boolean).join(" | ")}</p>
          </div>
        </div>
        {details.data?.title.overview && <p className="t-body line-clamp-2 max-w-2xl text-muted">{details.data.title.overview}</p>}
        <div className="flex flex-wrap gap-2">{genresOf(details.data?.title.genres).slice(0, 3).map((g) => <span key={g} className="rounded-full border border-border px-3 py-1 text-xs">{g}</span>)}</div>
        <div className="flex items-center gap-2">
          <button onClick={onPlay} className="btn-primary flex-1 sm:flex-none sm:min-w-[160px]">▶ Play</button>
          <Link to={`/title/${pick.id}`} className="btn-ghost whitespace-nowrap">Details</Link>
          <button onClick={() => setListOpen(true)} aria-label="Watchlist"
            className="btn-ghost size-11 shrink-0 !px-0 sm:w-auto sm:!px-4">
            <span className="sm:hidden">{details.data?.watchlist ? "✓" : "+"}</span>
            <span className="hidden whitespace-nowrap sm:inline">{details.data?.watchlist ? "✓ Watchlist" : "+ Watchlist"}</span>
          </button>
        </div>
        {picks.length > 1 && <div className="flex justify-center gap-1.5">{picks.map((p, i) => (
          <button key={p.id} aria-label={`Slide ${i + 1}`} onClick={() => setIdx(i)} className={`h-2 w-6 rounded ${i === cur ? "bg-text" : "bg-surface-2"}`} />
        ))}</div>}
      </div>
      <Sheet open={listOpen} onClose={() => setListOpen(false)} title="Add to list">
        <div className="flex flex-wrap gap-2 pb-2">
          <button aria-pressed={details.data?.watchlist ?? false}
            onClick={() => api.setWatchlist(pick.id, !(details.data?.watchlist ?? false)).then(() => { qc.invalidateQueries({ queryKey: ["details", pick.id] }); qc.invalidateQueries({ queryKey: ["watchlist"] }); })}
            className={`min-h-11 rounded-full px-4 text-sm ${details.data?.watchlist ? "bg-gold font-medium text-black" : "bg-surface-2 text-muted"}`}>
            {details.data?.watchlist ? "✓ " : "+ "}Watchlist
          </button>
          {collections.data?.map((c) => {
            const on = details.data?.collection_ids.includes(c.id) ?? false;
            return <button key={c.id} aria-pressed={on} onClick={() => api.setCollectionItem(c.id, pick.id, !on).then(() => { qc.invalidateQueries({ queryKey: ["details", pick.id] }); qc.invalidateQueries({ queryKey: ["collections"] }); })}
              className={`min-h-11 rounded-full px-4 text-sm ${on ? "bg-accent text-black" : "bg-surface-2 text-muted"}`}>{on ? "✓ " : "+ "}{c.name}</button>;
          })}
          {collections.data?.length === 0 && <p className="text-sm text-muted">No collections yet — create one in the Collections tab.</p>}
        </div>
      </Sheet>
    </section>
  );
}

function Mosaic({ items: all }: { items: TitleCard[] }) {
  const items = all.filter((t) => t.backdrop_path || t.poster_path).slice(0, 12);
  if (items.length === 0) return null;
  const quote = items.find((t) => t.tagline)?.tagline;
  return (
    <section className="mb-6">
      <SectionHeader title="Recently Added" count={items.length} to="/library?sort=added" />
      <div className="gutter grid grid-cols-2 gap-2 min-[480px]:grid-cols-3 lg:grid-cols-4 2xl:grid-cols-6">
        {items.map((t) => <MosaicTile key={t.id} title={t} />)}
      </div>
      {quote && <p className="gutter pt-3 text-center text-sm italic text-muted">“{quote}”</p>}
    </section>
  );
}
function MosaicTile({ title }: { title: TitleCard }) {
  // w780 thumb first, full backdrop on error (P6).
  const [thumbFailed, setThumbFailed] = useState(false);
  const src = thumbFailed
    ? (imageSrc(title.backdrop_path) ?? imageSrc(title.poster_path))
    : (imageSrc(thumbOf(title.backdrop_path)) ?? imageSrc(title.poster_path));
  return (
    <Link to={`/title/${title.id}`} aria-label={title.title} className="relative block aspect-video overflow-hidden rounded-[6px] bg-surface">
      {src && (
        <img
          src={src}
          alt=""
          loading="lazy"
          decoding="async"
          onError={() => setThumbFailed(true)}
          className="absolute inset-0 h-full w-full object-cover"
        />
      )}
      <span className="absolute inset-x-0 bottom-0 truncate bg-black/55 px-1.5 py-0.5 text-[10px]">{title.title}</span>
    </Link>
  );
}

function FilmOfDay({ title }: { title: TitleCard }) {
  const poster = imageSrc(title.poster_path);
  const details = useQuery({
    queryKey: ["details", title.id],
    queryFn: () => api.getDetails(title.id),
  });
  return (
    <section className="mb-6">
      <SectionHeader title="Film of the Day" />
      <Link to={`/title/${title.id}`} className="gutter mx-4 flex gap-4 rounded-panel border border-border bg-surface/60 p-4 md:mx-8">
        {poster && <img src={poster} alt="" decoding="async" className="aspect-[2/3] w-24 shrink-0 rounded-card object-cover" />}
        <div className="min-w-0">
          <h3 className="text-lg font-light uppercase tracking-[0.15em]">{title.title}</h3>
          <p className="text-xs text-gold">{[title.year, title.tmdb_rating ? `★ ${title.tmdb_rating.toFixed(1)}` : null].filter(Boolean).join(" · ")}</p>
          {details.data?.title.overview && <p className="mt-2 line-clamp-4 text-sm text-muted">{details.data.title.overview}</p>}
        </div>
      </Link>
    </section>
  );
}

function Row({ title, count, to, children }: { title: string; count?: number; to?: string; children: ReactNode }) {
  return (
    <section className="row-section mb-6">
      <SectionHeader title={title} count={count} to={to} />
      <div className="row-scroll gutter flex gap-3 overflow-x-auto pb-1">{children}</div>
    </section>
  );
}
function PosterRow({ title, to, items }: { title: string; to: string; items: TitleCard[] | undefined }) {
  if (!items || items.length === 0) return null;
  return (
    <Row title={title} count={items.length} to={to}>
      {items.map((t) => <div key={t.id} className="w-32 shrink-0 sm:w-40 xl:w-44"><PosterCard title={t} /></div>)}
    </Row>
  );
}
function ContinueCard({ item }: { item: ContinueItem }) {
  const play = usePlayer();
  const [thumbFailed, setThumbFailed] = useState(false);
  const img = thumbFailed
    ? (imageSrc(item.backdrop_path) ?? imageSrc(item.poster_path))
    : (imageSrc(thumbOf(item.backdrop_path)) ?? imageSrc(item.poster_path));
  const pct = item.duration_seconds > 0 ? Math.min(100, (item.progress_seconds / item.duration_seconds) * 100) : 0;
  const left = Math.max(0, item.duration_seconds - item.progress_seconds);
  return (
    <div className="w-64 shrink-0">
      <button aria-label={`Play ${item.title}`} onClick={() => play(item.file_id, item.progress_seconds)}
        className="relative block aspect-video w-full overflow-hidden rounded-card border border-border bg-surface">
        {img && (
          <img
            src={img}
            alt=""
            decoding="async"
            onError={() => setThumbFailed(true)}
            className="absolute inset-0 h-full w-full object-cover"
          />
        )}
        <span className="absolute inset-0 grid place-items-center bg-black/25"><PlayIcon className="size-9 text-white" /></span>
        {pct > 0 && <span className="absolute inset-x-0 bottom-0 h-1 bg-surface-2"><span className="block h-full bg-gold" style={{ width: `${pct}%` }} /></span>}
      </button>
      <div className="mt-1.5 flex items-baseline justify-between text-xs">
        <Link to={`/title/${item.title_id}`} className="min-w-0 truncate">
          {item.title}{item.season != null && item.episode != null && ` · S${pad(item.season)}E${pad(item.episode)}`}
        </Link>
        {left > 0 && item.duration_seconds > 0 && <span className="shrink-0 pl-2 text-muted">{fmtLeft(left)} left</span>}
      </div>
    </div>
  );
}
