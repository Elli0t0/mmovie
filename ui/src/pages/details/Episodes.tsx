import { useEffect, useState } from "react";
import { api, type EpisodeRow, type TitleDetails } from "../../api";
import { imageSrc, stillOf } from "../../api/images";
import { CheckIcon, ChevronRightIcon, PlayIcon } from "../../components/icons";
import { findNextUp, orderedSeasons, pad } from "./palette";

type Props = {
  data: TitleDetails;
  stills: boolean; // settings.episode_stills !== "off"
  onPlay: (fileId: number, progress: number) => void;
  onWatched: (fileId: number, watched: boolean) => void;
  onSeasonWatched: (fileIds: number[], watched: boolean) => void;
};

const seasonLabel = (s: number) => (s === 0 ? "Specials" : `Season ${s}`);
const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/** "2018-06-04" -> "Jun 4, 2018" (parsed by hand: no timezone shift). */
function fmtAirDate(iso: string | null): string | null {
  const m = iso?.match(/^(\d{4})-(\d{2})-(\d{2})/);
  if (!m) return null;
  const month = MONTHS[Number(m[2]) - 1];
  return month ? `${month} ${Number(m[3])}, ${m[1]}` : null;
}

function Thumb({ e, stills, rev, isNext }: {
  e: EpisodeRow; stills: boolean; rev: number; isNext: boolean;
}) {
  const [broken, setBroken] = useState(false);
  const src = stills && !broken ? imageSrc(stillOf(e.still_path)) : null;
  const pct = e.duration_seconds > 0
    ? Math.min(100, (e.progress_seconds / e.duration_seconds) * 100) : 0;
  return (
    <div className="relative aspect-video w-[112px] shrink-0 overflow-hidden rounded-md bg-white/[.05]">
      {src
        ? <img key={rev} src={src} alt="" loading="lazy" decoding="async"
            onError={() => setBroken(true)}
            className="absolute inset-0 size-full object-cover" />
        : <span className="absolute inset-0 grid place-items-center text-xl font-semibold text-white/25">
            {e.episode}
          </span>}
      {isNext && (
        <span className="absolute inset-0 grid place-items-center bg-black/30">
          <span className="grid size-8 place-items-center rounded-full bg-accent text-[#171106]">
            <PlayIcon className="size-3.5" />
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

/** Compact season accordion: one season expanded (next-up by default),
 * thin gold progress bar per season, one-line episode rows. */
export default function Episodes({ data, stills, onPlay, onWatched, onSeasonWatched }: Props) {
  const seasons = orderedSeasons(data.episodes);
  const nextUp = findNextUp(data.episodes);
  // Pinned once the user expands a season or marks anything watched,
  // so the open season never jumps after a mutation.
  const [sel, setSel] = useState<number | null>(null);
  const [rev, setRev] = useState(0);
  const expanded = sel ?? nextUp?.season ?? seasons[0];

  // Download the expanded season's stills once, then re-render the <img>s.
  // Errors are silent: offline just leaves the number tiles.
  useEffect(() => {
    if (!stills || expanded === undefined || expanded < 0) return;
    let live = true;
    api.cacheStills(data.title.id, expanded).then(
      () => { if (live) setRev((r) => r + 1); },
      () => {},
    );
    return () => { live = false; };
  }, [stills, expanded, data.title.id]);

  if (data.episodes.length === 0) return null;

  return (
    <section className="max-w-3xl" aria-label="Episodes">
      {seasons.map((s) => {
        const eps = data.episodes.filter((e) => e.season === s);
        const playable = eps.filter((e) => e.file_id != null);
        const total = playable.length || eps.length;
        const watchedN = playable.filter((e) => e.is_watched).length;
        const allWatched = playable.length > 0 && watchedN === playable.length;
        const open = expanded === s;
        const next = nextUp?.season === s ? nextUp : undefined;
        const toggleSeason = () => {
          setSel(s);
          const target = !allWatched;
          const ids = playable.filter((e) => e.is_watched !== target).map((e) => e.file_id!);
          if (ids.length) onSeasonWatched(ids, target);
        };
        return (
          <div key={s} className="border-b border-border">
            <div className="flex items-center">
              <button aria-expanded={open} onClick={() => setSel(open ? -1 : s)}
                className="flex min-h-12 min-w-0 flex-1 items-center gap-1.5 text-left">
                <span className="truncate text-[15px] font-semibold">{seasonLabel(s)}</span>
                <ChevronRightIcon
                  className={`size-4 shrink-0 text-muted transition-transform duration-150 ${open ? "rotate-90" : ""}`} />
              </button>
              <span className={`shrink-0 text-sm tabular-nums ${allWatched ? "text-success" : "text-muted"}`}>
                {watchedN}/{total}
              </span>
              <button aria-label={allWatched ? `Mark ${seasonLabel(s)} unwatched` : `Mark ${seasonLabel(s)} watched`}
                aria-pressed={allWatched} disabled={playable.length === 0} onClick={toggleSeason}
                className="grid size-11 shrink-0 place-items-center disabled:opacity-30">
                <CheckIcon className={`size-5 ${allWatched ? "text-success" : "text-white/35"}`} />
              </button>
            </div>
            <div className="h-[2px] rounded bg-white/10" aria-hidden>
              <div className="h-full rounded bg-accent transition-[width] duration-200"
                style={{ width: total ? `${(watchedN / total) * 100}%` : 0 }} />
            </div>
            {open && (
              <ul className="py-1">
                {eps.map((e) => {
                  const isNext = next?.id === e.id;
                  const dim = e.is_watched || e.file_id == null;
                  const meta = [
                    `E${pad(e.episode)}`,
                    fmtAirDate(e.air_date) ?? (e.runtime_min ? `${e.runtime_min} min` : null),
                    e.file_id == null ? "No file" : null,
                  ].filter(Boolean).join(" · ");
                  return (
                    <li key={e.id}
                      style={{ contentVisibility: "auto", containIntrinsicSize: "auto 76px" }}
                      className={`flex items-center gap-1 ${isNext ? "-mx-2 rounded-lg bg-surface-2 px-2" : ""}`}>
                      <button disabled={e.file_id == null}
                        onClick={() => onPlay(e.file_id!, e.progress_seconds)}
                        className="flex min-w-0 flex-1 items-center gap-3 py-2 text-left disabled:cursor-default">
                        <span className={dim && !isNext ? "opacity-55" : ""}>
                          <Thumb e={e} stills={stills} rev={rev} isNext={isNext} />
                        </span>
                        <span className={`min-w-0 flex-1 ${dim ? "opacity-55" : ""}`}>
                          <span className="block truncate text-[15px] font-medium leading-snug">
                            {e.name ?? `Episode ${e.episode}`}
                          </span>
                          <span className="mt-0.5 block truncate text-[13px] text-muted">{meta}</span>
                        </span>
                      </button>
                      {e.file_id != null && (
                        <button aria-label={e.is_watched ? "Mark unwatched" : "Mark watched"}
                          aria-pressed={e.is_watched}
                          onClick={() => { setSel(s); onWatched(e.file_id!, !e.is_watched); }}
                          className="grid size-11 shrink-0 place-items-center">
                          <CheckIcon className={`size-5 ${e.is_watched ? "text-success" : "text-white/35"}`} />
                        </button>
                      )}
                    </li>
                  );
                })}
              </ul>
            )}
          </div>
        );
      })}
    </section>
  );
}
