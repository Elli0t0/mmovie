import { useEffect, useMemo, useRef, useState, type ReactNode, type TouchEvent } from "react";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { Link } from "react-router-dom";
import { api, imageUrl, type ContinueItem, type Title } from "../api";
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
const genresOf = (t: Title): string[] => {
  try { const g = JSON.parse(t.genres ?? "[]"); return Array.isArray(g) ? g : []; } catch { return []; }
};
function useImg(path: string | null) {
  const [src, setSrc] = useState<string | null>(null);
  useEffect(() => { let live = true; imageUrl(path).then((u) => { if (live) setSrc(u); }); return () => { live = false; }; }, [path]);
  return src;
}

export default function Home() {
  const libraries = useQuery({ queryKey: ["libraries"], queryFn: api.listLibraries });
  const cont = useQuery({ queryKey: ["continue"], queryFn: api.continueWatching });
  const all = useQuery({ queryKey: ["titles", "home-all"], queryFn: () => api.listTitles({ sort: "added", limit: 1000 }) });
  const movies = useQuery({ queryKey: ["titles", "recent", "movie"], queryFn: () => api.listTitles({ kind: "movie", sort: "added", limit: 20 }) });
  const series = useQuery({ queryKey: ["titles", "recent", "series"], queryFn: () => api.listTitles({ kind: "series", sort: "added", limit: 20 }) });
  const favorites = useQuery({ queryKey: ["titles", "favorites"], queryFn: () => api.listTitles({ favorite: true, sort: "added", limit: 20 }) });

  const titles = useMemo(() => all.data ?? [], [all.data]);
  const heroPicks = useMemo(() => {
    const picks: Title[] = [];
    const first = cont.data?.[0];
    const contTitle = first ? titles.find((t) => t.id === first.title_id) : undefined;
    if (contTitle?.backdrop_path) picks.push(contTitle);
    for (const t of titles) {
      if (picks.length >= 5) break;
      if (t.backdrop_path && (t.match_status === "matched" || t.match_status === "manual") && !picks.some((p) => p.id === t.id)) picks.push(t);
    }
    return picks;
  }, [cont.data, titles]);

  const today = new Date();
  const mmdd = `${pad(today.getMonth() + 1)}-${pad(today.getDate())}`;
  const onThisDay = titles.filter((t) => t.release_date?.slice(5) === mmdd);
  const filmOfDay = useMemo(() => {
    const pool = titles.filter((t) => t.poster_path && (t.match_status === "matched" || t.match_status === "manual"));
    if (!pool.length) return undefined;
    const key = `${today.getFullYear()}-${mmdd}`;
    let h = 0; for (const c of key) h = (h * 31 + c.charCodeAt(0)) >>> 0;
    return pool[h % pool.length];
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [titles, mmdd]);

  const noLibraries = libraries.data != null && libraries.data.length === 0;
  const loading = cont.isLoading || all.isLoading;
  if (noLibraries) return (
    <div className="ambient-home min-h-full py-4">
      <h1 className="page-title px-4 pb-4">Home</h1>
      <div className="px-4 pt-10 text-center">
        <p className="mb-4 text-sm text-muted">Nothing here yet. Add a library folder and scan it to see your movies and series.</p>
        <Link to="/settings" className="inline-flex min-h-11 items-center rounded-panel bg-accent px-5 text-sm font-medium text-white">Add a folder in Settings</Link>
      </div>
    </div>
  );
  return (
    <div className="ambient-home min-h-full pb-4">
      {heroPicks.length > 0 ? <Hero picks={heroPicks} cont={cont.data ?? []} /> : <h1 className="page-title px-4 py-4">Home</h1>}
      {loading && <p className="px-4 pt-4 text-sm text-muted">Loading…</p>}
      {!loading && titles.length === 0 && <p className="px-4 pt-4 text-sm text-muted">No titles yet. Scan a library folder in Settings.</p>}
      {titles.length > 0 && <RandomPick />}
      {(cont.data?.length ?? 0) > 0 && (
        <div className="pt-5"><Row title="Continue Watching" count={cont.data!.length}>
          {cont.data!.map((c) => <ContinueCard key={c.file_id} item={c} />)}
        </Row></div>
      )}
      {titles.length > 0 && <Mosaic items={titles.slice(0, 9)} />}
      {filmOfDay && <FilmOfDay title={filmOfDay} />}
      <PosterRow title="Recently Added Movies" to="/library?kind=movie&sort=added" items={movies.data} />
      <PosterRow title="Recently Added Series" to="/library?kind=series&sort=added" items={series.data} />
      <PosterRow title="Favorites" to="/library?fav=1" items={favorites.data} />
      {onThisDay.length > 0 && <PosterRow title="On This Day" to="/library" items={onThisDay} />}
    </div>
  );
}

function Hero({ picks, cont }: { picks: Title[]; cont: ContinueItem[] }) {
  const [idx, setIdx] = useState(0);
  const [paused, setPaused] = useState(false);
  const [listOpen, setListOpen] = useState(false);
  const touchX = useRef<number | null>(null);
  const play = usePlayer();
  const qc = useQueryClient();
  const cur = idx % picks.length;
  const pick = picks[cur];
  const backdrop = useImg(pick.backdrop_path);
  const poster = useImg(pick.poster_path);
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
    <section className="relative h-[62dvh] min-h-[380px] overflow-hidden" onTouchStart={onTouchStart} onTouchEnd={onTouchEnd}>
      {backdrop && <img src={backdrop} alt="" className="absolute inset-0 h-full w-full object-cover" />}
      <div className="absolute inset-0 bg-gradient-to-t from-bg via-bg/70 to-transparent" />
      {pick.tmdb_rating != null && <div className="absolute right-4 top-4"><ScoreRing value={pick.tmdb_rating} /></div>}
      <div className="absolute inset-x-0 bottom-0 space-y-3 p-4">
        <div className="flex items-end gap-3">
          {poster && <img src={poster} alt="" className="hidden w-16 shrink-0 rounded-card border border-border min-[380px]:block" />}
          <div className="min-w-0">
            {pick.tagline && <p className="truncate text-[10px] uppercase tracking-[0.3em] text-muted">{pick.tagline}</p>}
            <h1 className="text-3xl font-light uppercase leading-tight tracking-[0.2em]">{pick.title}</h1>
            <p className="text-xs text-muted">{[pick.year, pick.runtime_min ? fmtRuntime(pick.runtime_min) : null].filter(Boolean).join(" | ")}</p>
          </div>
        </div>
        {pick.overview && <p className="line-clamp-2 text-sm text-muted">{pick.overview}</p>}
        <div className="flex flex-wrap gap-2">{genresOf(pick).slice(0, 3).map((g) => <span key={g} className="rounded-full border border-border px-3 py-1 text-xs">{g}</span>)}</div>
        <div className="flex gap-2">
          <button onClick={onPlay} className="min-h-11 flex-1 rounded-full bg-white px-5 text-sm font-medium text-black">▶ Play</button>
          <Link to={`/title/${pick.id}`} className="grid min-h-11 place-items-center rounded-full border border-border px-5 text-sm">Details</Link>
          <button onClick={() => setListOpen(true)} className="min-h-11 rounded-full border border-border px-4 text-sm">{details.data?.watchlist ? "✓ Watchlist" : "+ Watchlist"}</button>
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
              className={`min-h-11 rounded-full px-4 text-sm ${on ? "bg-accent text-white" : "bg-surface-2 text-muted"}`}>{on ? "✓ " : "+ "}{c.name}</button>;
          })}
          {collections.data?.length === 0 && <p className="text-sm text-muted">No collections yet — create one in the Collections tab.</p>}
        </div>
      </Sheet>
    </section>
  );
}

function Mosaic({ items }: { items: Title[] }) {
  const quote = items.find((t) => t.tagline)?.tagline;
  return (
    <section className="mb-6">
      <SectionHeader title="Recently Added" count={items.length} to="/library?sort=added" />
      <div className="grid grid-cols-3 gap-1.5 px-4">
        {items.map((t) => <MosaicTile key={t.id} title={t} />)}
      </div>
      {quote && <p className="px-4 pt-3 text-center text-sm italic text-muted">“{quote}”</p>}
    </section>
  );
}
function MosaicTile({ title }: { title: Title }) {
  const src = useImg(title.backdrop_path ?? title.poster_path);
  return (
    <Link to={`/title/${title.id}`} aria-label={title.title} className="relative block aspect-video overflow-hidden rounded-[6px] bg-surface">
      {src && <img src={src} alt="" loading="lazy" className="h-full w-full object-cover" />}
      <span className="absolute inset-x-0 bottom-0 truncate bg-black/55 px-1.5 py-0.5 text-[10px]">{title.title}</span>
    </Link>
  );
}

function FilmOfDay({ title }: { title: Title }) {
  const poster = useImg(title.poster_path);
  return (
    <section className="mb-6">
      <SectionHeader title="Film of the Day" />
      <Link to={`/title/${title.id}`} className="mx-4 flex gap-4 rounded-panel border border-border bg-surface/60 p-4">
        {poster && <img src={poster} alt="" className="w-24 shrink-0 rounded-card object-cover" />}
        <div className="min-w-0">
          <h3 className="text-lg font-light uppercase tracking-[0.15em]">{title.title}</h3>
          <p className="text-xs text-gold">{[title.year, title.tmdb_rating ? `★ ${title.tmdb_rating.toFixed(1)}` : null].filter(Boolean).join(" · ")}</p>
          {title.overview && <p className="mt-2 line-clamp-4 text-sm text-muted">{title.overview}</p>}
        </div>
      </Link>
    </section>
  );
}

function Row({ title, count, to, children }: { title: string; count?: number; to?: string; children: ReactNode }) {
  return (
    <section className="mb-6">
      <SectionHeader title={title} count={count} to={to} />
      <div className="flex gap-3 overflow-x-auto px-4 pb-1">{children}</div>
    </section>
  );
}
function PosterRow({ title, to, items }: { title: string; to: string; items: Title[] | undefined }) {
  if (!items || items.length === 0) return null;
  return (
    <Row title={title} count={items.length} to={to}>
      {items.map((t) => <div key={t.id} className="w-28 shrink-0 sm:w-36"><PosterCard title={t} /></div>)}
    </Row>
  );
}
function ContinueCard({ item }: { item: ContinueItem }) {
  const play = usePlayer();
  const img = useImg(item.backdrop_path ?? item.poster_path);
  const pct = item.duration_seconds > 0 ? Math.min(100, (item.progress_seconds / item.duration_seconds) * 100) : 0;
  const left = Math.max(0, item.duration_seconds - item.progress_seconds);
  return (
    <div className="w-64 shrink-0">
      <button aria-label={`Play ${item.title}`} onClick={() => play(item.file_id, item.progress_seconds)}
        className="relative block aspect-video w-full overflow-hidden rounded-card border border-border bg-surface">
        {img && <img src={img} alt="" className="h-full w-full object-cover" />}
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
