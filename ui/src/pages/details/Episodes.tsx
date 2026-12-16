import { useEffect, useState } from "react";
import { api, type EpisodeRow, type TitleDetails } from "../../api";
import { imageSrc, stillOf } from "../../api/images";
import { CheckIcon, PlayIcon } from "../../components/icons";
import { findNextUp, orderedSeasons } from "./palette";

type Props = {
  data: TitleDetails;
  stills: boolean; // settings.episode_stills !== "off"
  onPlay: (fileId: number, progress: number) => void;
  onWatched: (fileId: number, watched: boolean) => void;
  onSeasonWatched: (fileIds: number[], watched: boolean) => void;
};

const seasonLabel = (s: number) => (s === 0 ? "Specials" : `Season ${s}`);

function Thumb({ e, stills, rev, isNext }: {
  e: EpisodeRow; stills: boolean; rev: number; isNext: boolean;
}) {
  const [broken, setBroken] = useState(false);
  const src = stills && !broken ? imageSrc(stillOf(e.still_path)) : null;
  const pct = e.duration_seconds > 0
    ? Math.min(100, (e.progress_seconds / e.duration_seconds) * 100) : 0;
  return (
    <div className="relative aspect-video w-28 shrink-0 overflow-hidden rounded-lg bg-white/[.05] sm:w-36">
      {src
        ? <img key={rev} src={src} alt="" loading="lazy" decoding="async"
            onError={() => setBroken(true)}
            className="absolute inset-0 size-full object-cover" />
        : <span className="absolute inset-0 grid place-items-center text-2xl font-semibold text-white/25">
            {e.episode}
          </span>}
      {src && (
        <span className="absolute bottom-1 left-1 rounded bg-black/65 px-1.5 text-[11px] font-semibold leading-5">
          {e.episode}
        </span>
      )}
      {isNext && (
        <span className="absolute inset-0 grid place-items-center bg-black/30">
          <span className="grid size-9 place-items-center rounded-full bg-accent text-[#171106]">
            <PlayIcon className="size-4" />
          </span>
        </span>
      )}
      {pct > 0 && !e.is_watched && (
        <span className="absolute inset-x-0 bottom-0 h-[3px] bg-black/50">
          <span className="block h-full bg-accent" style={{ width: `${pct}%` }} />
        </span>
      )}
    </div>
  );
}

/** Phase E: flat episode list — season select, progress line, still
 * thumbnails, one highlighted Up-next row, one ✓ per row. */
export default function Episodes({ data, stills, onPlay, onWatched, onSeasonWatched }: Props) {
  const seasons = orderedSeasons(data.episodes);
  const nextUp = findNextUp(data.episodes);
  const [sel, setSel] = useState<number | null>(null);
  const [rev, setRev] = useState(0);
  const season = sel ?? nextUp?.season ?? seasons[0];

  // Download this season's stills once, then re-render the <img>s.
  // Errors are silent: offline just leaves the number tiles.
  useEffect(() => {
    if (!stills || season === undefined) return;
    let live = true;
    api.cacheStills(data.title.id, season).then(
      () => { if (live) setRev((r) => r + 1); },
      () => {},
    );
    return () => { live = false; };
  }, [stills, season, data.title.id]);

  if (data.episodes.length === 0) return null;

  const eps = data.episodes.filter((e) => e.season === season);
  const playable = eps.filter((e) => e.file_id != null);
  const watchedN = playable.filter((e) => e.is_watched).length;
  const allWatched = playable.length > 0 && watchedN === playable.length;
  const next = nextUp?.season === season ? nextUp : undefined;

  const toggleAll = () => {
    setSel(season); // never jump seasons after mutating
    const target = !allWatched;
    const ids = playable.filter((e) => e.is_watched !== target).map((e) => e.file_id!);
    if (ids.length) onSeasonWatched(ids, target);
  };

  return (
    <section className="max-w-3xl" aria-label="Episodes">
      <div className="flex items-center justify-between gap-3">
        <h2 className="t-eyebrow">Episodes</h2>
        {seasons.length > 1
          ? <select aria-label="Season" value={season}
              onChange={(ev) => setSel(Number(ev.target.value))}
              className="pill pill-active">
              {seasons.map((s) => <option key={s} value={s}>{seasonLabel(s)}</option>)}
            </select>
          : <span className="text-sm font-medium">{seasonLabel(season)}</span>}
      </div>

      <div className="mt-3 flex items-center gap-3">
        <span className="shrink-0 text-xs text-muted">{watchedN} of {playable.length} watched</span>
        <span className="h-[2px] min-w-0 flex-1 rounded bg-white/10">
          <span className="block h-full rounded bg-accent transition-[width] duration-200"
            style={{ width: playable.length ? `${(watchedN / playable.length) * 100}%` : 0 }} />
        </span>
        <button className="min-h-11 shrink-0 text-xs font-medium text-accent" onClick={toggleAll}>
          {allWatched ? "Mark all unwatched" : "Mark all watched"}
        </button>
      </div>

      <ul className="mt-1">
        {eps.map((e) => {
          const isNext = next?.id === e.id;
          const dim = e.is_watched || e.file_id == null;
          return (
            <li key={e.id} style={{ contentVisibility: "auto", containIntrinsicSize: "auto 92px" }}
              className={`flex items-center gap-2 border-t border-border py-2.5 ${isNext ? "-mx-3 rounded-xl border-transparent bg-surface-2 px-3" : ""}`}>
              <button disabled={e.file_id == null} onClick={() => onPlay(e.file_id!, e.progress_seconds)}
                className="flex min-w-0 flex-1 items-start gap-3 text-left disabled:cursor-default">
                <Thumb e={e} stills={stills} rev={rev} isNext={isNext} />
                <span className={`min-w-0 flex-1 ${dim ? "opacity-55" : ""}`}>
                  {isNext && <span className="t-eyebrow !text-accent">Up next</span>}
                  <span className="block line-clamp-2 text-[15px] font-medium leading-snug">
                    {e.name ?? `Episode ${e.episode}`}
                  </span>
                  <span className="mt-0.5 block text-xs text-muted">
                    {[e.runtime_min && `${e.runtime_min} min`, e.file_id == null && "No file"]
                      .filter(Boolean).join(" · ")}
                  </span>
                  {e.overview && (
                    <span className="mt-1 line-clamp-2 block text-xs leading-snug text-muted">
                      {e.overview}
                    </span>
                  )}
                </span>
              </button>
              {e.file_id != null && (
                <button aria-label={e.is_watched ? "Mark unwatched" : "Mark watched"}
                  aria-pressed={e.is_watched}
                  onClick={() => onWatched(e.file_id!, !e.is_watched)}
                  className="grid size-11 shrink-0 place-items-center self-center">
                  <CheckIcon className={`size-5 ${e.is_watched ? "text-success" : "text-white/35"}`} />
                </button>
              )}
            </li>
          );
        })}
      </ul>
    </section>
  );
}
