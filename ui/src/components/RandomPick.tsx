import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { Link } from "react-router-dom";
import { api, imageUrl, type Title } from "../api";
import Sheet from "./Sheet";
import { ShuffleIcon } from "./icons";
import { toast } from "./toast";
import { usePlayer } from "../hooks/usePlayer";

const fmtRuntime = (m: number) => (m >= 60 ? `${Math.floor(m / 60)}h ${m % 60}m` : `${m}m`);
const genresOf = (t: Title): string[] => {
  try { const g = JSON.parse(t.genres ?? "[]"); return Array.isArray(g) ? g : []; } catch { return []; }
};
function glow(hex: string | null): string | undefined {
  if (!hex || !/^#[0-9a-f]{6}$/i.test(hex)) return undefined;
  const n = parseInt(hex.slice(1), 16);
  const [r, g, b] = [(n >> 16) & 255, (n >> 8) & 255, n & 255];
  return `radial-gradient(120% 90% at 50% 0%, rgba(${r},${g},${b},0.45) 0%, rgba(${r},${g},${b},0.12) 55%, transparent 100%)`;
}
const randomOf = (pool: Title[], excludeId?: number) => {
  const choices = pool.length > 1 && excludeId != null ? pool.filter((t) => t.id !== excludeId) : pool;
  return choices[Math.floor(Math.random() * choices.length)];
};

/** G8 Extras: shuffle an unwatched title, reveal its poster, Play / Details / Reroll. */
export default function RandomPick() {
  const [open, setOpen] = useState(false);
  const [pick, setPick] = useState<Title | null>(null);
  const [shuffling, setShuffling] = useState(false);
  const [posterFor, setPosterFor] = useState<{ path: string; url: string | null } | null>(null);
  const timer = useRef<number | null>(null);
  const startedFor = useRef(0);
  const play = usePlayer();
  const pool = useQuery({
    queryKey: ["titles", "unwatched-pool"],
    queryFn: () => api.listTitles({ watched: false, limit: 1000 }),
    enabled: open,
  });
  const titles = useMemo(() => pool.data ?? [], [pool.data]);

  const stopTimer = () => { if (timer.current != null) { clearInterval(timer.current); timer.current = null; } };
  const shuffle = useCallback((items: Title[], excludeId?: number) => {
    if (!items.length) return;
    stopTimer();
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
      setPick(randomOf(items, excludeId));
      return;
    }
    setShuffling(true);
    setPick(randomOf(items, excludeId));
    let ticks = 0;
    timer.current = window.setInterval(() => {
      ticks += 1;
      if (ticks >= 10) {
        stopTimer();
        setShuffling(false);
        setPick(randomOf(items, excludeId));
      } else {
        setPick(randomOf(items));
      }
    }, 90);
  }, []);

  useEffect(() => {
    if (open && titles.length && startedFor.current !== titles.length) {
      startedFor.current = titles.length;
      shuffle(titles);
    }
  }, [open, titles, shuffle]);
  useEffect(() => stopTimer, []);

  useEffect(() => {
    const path = pick?.poster_path;
    if (!path) return;
    let live = true;
    imageUrl(path).then((u) => { if (live) setPosterFor({ path, url: u }); });
    return () => { live = false; };
  }, [pick?.poster_path]);
  const poster = posterFor && posterFor.path === pick?.poster_path ? posterFor.url : null;
  const close = () => {
    stopTimer(); setShuffling(false); setPick(null); startedFor.current = 0; setOpen(false);
  };

  const onPlay = async () => {
    if (!pick) return;
    const d = await api.getDetails(pick.id).catch(() => null);
    const ep = d?.episodes.find((e) => e.file_id != null && !e.is_watched) ?? d?.episodes.find((e) => e.file_id != null);
    const fileId = d?.file_id ?? ep?.file_id;
    if (fileId != null) {
      close();
      play(fileId, d?.file_id != null ? d.progress_seconds : (ep?.progress_seconds ?? 0));
    } else toast.error("No playable file for this title");
  };

  return (
    <>
      <div className="px-4 pt-5">
        <button onClick={() => setOpen(true)}
          className="flex min-h-11 w-full items-center gap-3 rounded-panel border border-border bg-surface/60 p-4 text-left">
          <span className="grid size-11 shrink-0 place-items-center rounded-full bg-gold/15 text-gold">
            <ShuffleIcon className="size-5" />
          </span>
          <span className="min-w-0">
            <span className="block text-sm font-medium">Can&apos;t decide?</span>
            <span className="block text-xs text-muted">Random pick from your unwatched titles</span>
          </span>
        </button>
      </div>
      <Sheet open={open} onClose={close} title="Random pick">
        <div className="rounded-panel px-2 pb-2 pt-4" style={{ backgroundImage: glow(pick?.ambient_rgb ?? null) }}>
          {pool.isLoading && <p className="py-10 text-center text-sm text-muted">Shuffling…</p>}
          {!pool.isLoading && titles.length === 0 && (
            <p className="py-10 text-center text-sm text-muted">Nothing unwatched left — you&apos;ve seen it all.</p>
          )}
          {pick && (
            <div className="flex flex-col items-center text-center">
              <div className={`relative h-60 w-40 shrink-0 overflow-hidden rounded-card border border-border bg-surface-2 transition duration-150 ${shuffling ? "scale-95 opacity-70" : "scale-100 opacity-100"}`}>
                {poster
                  ? <img src={poster} alt="" className="absolute inset-0 h-full w-full object-cover" />
                  : <span className="grid h-full place-items-center text-5xl font-light text-muted">{pick.title.slice(0, 1)}</span>}
              </div>
              <h3 className="mt-4 max-w-full break-words text-xl font-light uppercase tracking-[0.12em]">{pick.title}</h3>
              <p className="mt-1 text-xs text-muted">
                {[pick.kind === "series" ? "Series" : "Movie", pick.year, pick.runtime_min ? fmtRuntime(pick.runtime_min) : null]
                  .filter(Boolean).join(" · ")}
              </p>
              <p className="mt-1 text-xs">
                {pick.tmdb_rating != null && <span className="text-gold">★ {pick.tmdb_rating.toFixed(1)} TMDB</span>}
                {pick.imdb_rating != null && pick.imdb_rating > 0 && <span className="text-gold">{"  "}★ {pick.imdb_rating.toFixed(1)} IMDb</span>}
              </p>
              {genresOf(pick).length > 0 && (
                <div className="mt-3 flex flex-wrap justify-center gap-2">
                  {genresOf(pick).slice(0, 3).map((g) => (
                    <span key={g} className="rounded-full border border-border px-3 py-1 text-xs">{g}</span>
                  ))}
                </div>
              )}
              {pick.overview && <p className="mt-3 line-clamp-3 text-sm text-muted">{pick.overview}</p>}
              <div className="mt-5 flex w-full gap-2">
                <button onClick={onPlay} disabled={shuffling}
                  className="min-h-11 flex-1 rounded-full bg-white px-5 text-sm font-medium text-black disabled:opacity-50">▶ Play</button>
                <Link to={`/title/${pick.id}`} onClick={close}
                  className="grid min-h-11 place-items-center rounded-full border border-border px-5 text-sm">Details</Link>
                <button onClick={() => shuffle(titles, pick.id)} disabled={shuffling || titles.length < 2}
                  className="flex min-h-11 items-center gap-1.5 rounded-full border border-border px-4 text-sm disabled:opacity-50">
                  <ShuffleIcon className="size-4" /> Reroll
                </button>
              </div>
            </div>
          )}
        </div>
      </Sheet>
    </>
  );
}
