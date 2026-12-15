import { useEffect, useState } from "react";
import { useNavigate, useParams } from "react-router-dom";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { api, imageUrl, type TmdbHit } from "../api";
import { CheckIcon, ChevronLeftIcon, HeartIcon, PlayIcon } from "../components/icons";
import RatingStars from "../components/RatingStars";
import ScoreRing from "../components/ScoreRing";
import Sheet from "../components/Sheet";
import { toast } from "../components/toast";
import { usePlayer } from "../hooks/usePlayer";

function parseJson<T>(s: string | null, fallback: T): T {
  if (!s) return fallback;
  try {
    return JSON.parse(s) as T;
  } catch {
    return fallback;
  }
}

const pad = (n: number) => String(n).padStart(2, "0");

/** "#rrggbb" -> rgba() darkened toward black, or null if invalid. */
function ambientTint(hex: string | null, alpha: number, darken = 0.45): string | null {
  if (!hex || !/^#[0-9a-f]{6}$/i.test(hex)) return null;
  const n = parseInt(hex.slice(1), 16);
  const [r, g, b] = [(n >> 16) & 255, (n >> 8) & 255, n & 255].map((v) =>
    Math.round(v * darken),
  );
  return `rgba(${r}, ${g}, ${b}, ${alpha})`;
}

type CastMember = { name: string; character: string | null; profile?: string | null };

function CastAvatar({ member }: { member: CastMember }) {
  const [src, setSrc] = useState<string | null>(null);
  const [broken, setBroken] = useState(false);
  useEffect(() => {
    imageUrl(member.profile ?? null).then(setSrc);
  }, [member.profile]);
  if (src && !broken)
    return (
      <img
        src={src}
        alt={member.name}
        loading="lazy"
        onError={() => setBroken(true)}
        className="mx-auto size-14 rounded-full object-cover"
      />
    );
  return (
    <div className="mx-auto grid size-14 place-items-center rounded-full bg-surface-2 text-sm font-semibold text-muted">
      {member.name.split(" ").map((w) => w[0]).slice(0, 2).join("")}
    </div>
  );
}

export default function Details() {
  const { id } = useParams();
  const titleId = Number(id);
  const nav = useNavigate();
  const qc = useQueryClient();
  const play = usePlayer();
  const { data } = useQuery({
    queryKey: ["details", titleId],
    queryFn: () => api.getDetails(titleId),
  });
  const collections = useQuery({
    queryKey: ["collections"],
    queryFn: api.listCollections,
  });
  const [backdrop, setBackdrop] = useState<string | null>(null);
  const [poster, setPoster] = useState<string | null>(null);
  const [notes, setNotes] = useState<string | null>(null);
  const [fixQuery, setFixQuery] = useState("");
  const [hits, setHits] = useState<TmdbHit[]>([]);
  const [seasonSel, setSeasonSel] = useState<number | null>(null);
  const [overviewOpen, setOverviewOpen] = useState(false);
  const [fixOpen, setFixOpen] = useState<boolean | null>(null);
  const [listOpen, setListOpen] = useState(false);

  useEffect(() => {
    imageUrl(data?.title.backdrop_path ?? null).then(setBackdrop);
    imageUrl(data?.title.poster_path ?? null).then(setPoster);
  }, [data?.title.backdrop_path, data?.title.poster_path]);

  const invalidateDetails = () => {
    qc.invalidateQueries({ queryKey: ["details", titleId] });
    qc.invalidateQueries({ queryKey: ["titles"] });
    qc.invalidateQueries({ queryKey: ["continue"] });
  };
  const saveUser = useMutation({
    mutationFn: (v: { rating: number | null; notes: string | null; favorite: boolean }) =>
      api.setUserData(titleId, v.rating, v.notes, v.favorite),
    onSuccess: invalidateDetails,
  });
  const watched = useMutation({
    mutationFn: (v: { fileId: number; watched: boolean }) =>
      api.setFileWatched(v.fileId, v.watched),
    onSuccess: invalidateDetails,
  });

  const backButton = (
    <button
      aria-label="Back"
      onClick={() => nav(-1)}
      className="fixed left-3 top-[calc(env(safe-area-inset-top)+0.5rem)] z-30 grid size-11 place-items-center rounded-full bg-black/60 text-white"
    >
      <ChevronLeftIcon className="size-6" />
    </button>
  );

  if (!data)
    return (
      <div>
        {backButton}
        <p className="p-6 pt-16 text-muted">Loading…</p>
      </div>
    );
  const t = data.title;
  const genres = parseJson<string[]>(t.genres, []);
  const cast = parseJson<CastMember[]>(t.cast_json, []);

  const seasons = [...new Set(data.episodes.map((e) => e.season))];
  const nextUp = data.episodes.find((e) => e.file_id != null && !e.is_watched);
  const firstEp = data.episodes.find((e) => e.file_id != null);
  const season = seasonSel ?? nextUp?.season ?? seasons[0];
  const isSeries = t.kind === "series";
  const primaryEp = nextUp ?? firstEp;
  const showFix = fixOpen ?? (t.match_status === "pending" || t.match_status === "not_found");

  const ambient = ambientTint(t.ambient_rgb, 0.85);
  const ambientSoft = ambientTint(t.ambient_rgb, 0.35, 0.7);
  return (
    <div
      style={
        ambient
          ? {
              backgroundImage: `linear-gradient(180deg, ${ambient} 0px, ${ambientSoft} 420px, transparent 720px)`,
            }
          : undefined
      }
    >
      {backButton}
      {backdrop && (
        <div className="relative h-[52dvh] min-h-[320px] overflow-hidden bg-surface sm:h-[60dvh]">
          <img src={backdrop} alt="" className="absolute inset-0 h-full w-full object-cover" />
          <div className="absolute inset-0 bg-gradient-to-t from-bg via-bg/60 to-transparent" />
          {t.tmdb_rating != null && (
            <div className="absolute right-4 top-[calc(env(safe-area-inset-top)+0.5rem)] rounded-full bg-black/50 p-1">
              <ScoreRing value={t.tmdb_rating} />
            </div>
          )}
        </div>
      )}
      <div className={`flex gap-4 px-4 sm:gap-6 sm:px-6 ${backdrop ? "" : "pt-16"}`}>
        {poster && (
          <div
            className={`relative h-[168px] w-28 shrink-0 self-start overflow-hidden rounded-card bg-surface sm:h-[240px] sm:w-40 ${backdrop ? "-mt-24" : ""}`}
          >
            <img src={poster} alt={t.title} className="absolute inset-0 h-full w-full object-cover" />
          </div>
        )}
        <div className="min-w-0 flex-1 pt-4">
          {t.tagline && (
            <p className="truncate text-[10px] uppercase tracking-[0.3em] text-muted">{t.tagline}</p>
          )}
          <h1 className="text-3xl font-light uppercase leading-tight tracking-[0.2em]">{t.title}</h1>
          <p className="mt-1 text-sm text-muted">
            {[
              t.year,
              t.runtime_min ? `${t.runtime_min} min` : null,
              !backdrop && t.tmdb_rating ? `TMDB ★ ${t.tmdb_rating.toFixed(1)}` : null,
            ]
              .filter(Boolean)
              .join(" | ")}
          </p>
          {genres.length > 0 && (
            <div className="mt-2 flex flex-wrap gap-1.5">
              {genres.map((g) => (
                <span key={g} className="rounded-full border border-border px-3 py-1 text-xs">
                  {g}
                </span>
              ))}
            </div>
          )}
        </div>
      </div>

      <div className="max-w-3xl space-y-6 px-4 py-5 sm:px-6">
        <div>
          <div className="flex items-center gap-2">
            {isSeries
              ? primaryEp?.file_id != null && (
                  <button
                    className="flex min-h-11 flex-1 items-center justify-center gap-2 whitespace-nowrap rounded-panel bg-accent px-5 text-sm font-medium text-white"
                    onClick={() => void play(primaryEp.file_id!, primaryEp.progress_seconds)}
                  >
                    <PlayIcon className="size-5" />
                    {nextUp
                      ? `${nextUp.progress_seconds > 30 ? "Resume" : "Play"} S${pad(nextUp.season)}E${pad(nextUp.episode)}`
                      : "Watch again"}
                  </button>
                )
              : data.file_id != null && (
                  <button
                    className="flex min-h-11 flex-1 items-center justify-center gap-2 whitespace-nowrap rounded-panel bg-accent px-5 text-sm font-medium text-white"
                    onClick={() => void play(data.file_id!, data.progress_seconds)}
                  >
                    <PlayIcon className="size-5" />
                    {data.progress_seconds > 30 && !data.is_watched ? "Resume" : "Play"}
                  </button>
                )}
            <button
              aria-label={data.favorite ? "Remove from favorites" : "Add to favorites"}
              aria-pressed={data.favorite}
              className={`grid size-11 shrink-0 place-items-center rounded-panel bg-surface ${data.favorite ? "text-danger" : "text-muted"}`}
              onClick={() =>
                saveUser.mutate({ rating: data.rating, notes: data.notes, favorite: !data.favorite })
              }
            >
              <HeartIcon className="size-6" />
            </button>
            <button
              className="min-h-11 shrink-0 whitespace-nowrap rounded-full border border-border px-4 text-sm"
              onClick={() => setListOpen(true)}
            >
              {data.watchlist ? "✓ Watchlist" : "+ Watchlist"}
            </button>
            {!isSeries && data.file_id != null && (
              <button
                className="min-h-11 shrink-0 whitespace-nowrap rounded-panel bg-surface px-4 text-sm"
                onClick={() => watched.mutate({ fileId: data.file_id!, watched: !data.is_watched })}
              >
                {data.is_watched ? "Mark unwatched" : "Mark watched"}
              </button>
            )}
          </div>
          <div className="mt-3 flex items-center gap-2">
            <span className="text-sm text-muted">My rating</span>
            <RatingStars
              value={data.rating}
              onChange={(rating) =>
                saveUser.mutate({ rating, notes: data.notes, favorite: data.favorite })
              }
            />
          </div>
        </div>

        {t.overview && (
          <div>
            <p className={overviewOpen ? "" : "line-clamp-4"}>{t.overview}</p>
            {t.overview.length > 280 && (
              <button className="mt-1 min-h-11 text-sm text-accent" onClick={() => setOverviewOpen(!overviewOpen)}>
                {overviewOpen ? "Less" : "More"}
              </button>
            )}
          </div>
        )}
        {cast.length > 0 && (
          <div>
            <h2 className="mb-2 font-medium">Cast</h2>
            <div className="flex gap-3 overflow-x-auto pb-1">
              {cast.slice(0, 15).map((c) => (
                <div key={`${c.name}-${c.profile ?? ""}`} className="w-20 shrink-0 text-center">
                  <CastAvatar member={c} />
                  <p className="mt-1 line-clamp-2 text-xs leading-tight">{c.name}</p>
                  {c.character && <p className="line-clamp-1 text-[11px] text-muted">{c.character}</p>}
                </div>
              ))}
            </div>
          </div>
        )}

        {data.episodes.length > 0 && (
          <div>
            <div className="mb-2 flex items-center justify-between gap-2">
              <h2 className="font-medium">Episodes</h2>
              <button
                className="min-h-11 px-2 text-sm text-accent"
                onClick={() => {
                  const ids = data.episodes
                    .filter((e) => e.season === season && e.file_id != null)
                    .map((e) => e.file_id!);
                  if (ids.length)
                    api.setFilesWatched(ids, true).then(invalidateDetails);
                }}
              >
                Mark season watched
              </button>
            </div>
            {seasons.length > 1 && (
              <div className="mb-2 flex gap-2 overflow-x-auto pb-1">
                {seasons.map((s) => (
                  <button
                    key={s}
                    onClick={() => setSeasonSel(s)}
                    className={`min-h-11 shrink-0 rounded-full px-4 text-sm ${season === s ? "bg-accent text-white" : "bg-surface text-muted"}`}
                  >
                    {s === 0 ? "Specials" : `Season ${s}`}
                  </button>
                ))}
              </div>
            )}
            <ul>
              {data.episodes
                .filter((e) => e.season === season)
                .map((e) => (
                  <li key={e.id} className="flex items-center gap-1 border-b border-border">
                    <button
                      disabled={e.file_id == null}
                      onClick={() => void play(e.file_id!, e.progress_seconds)}
                      className="flex min-h-14 min-w-0 flex-1 items-center gap-3 text-left disabled:opacity-40"
                    >
                      <span className="w-7 shrink-0 text-center text-sm text-muted">{e.episode}</span>
                      <span className="min-w-0 flex-1">
                        <span className="block truncate text-sm">{e.name ?? `Episode ${e.episode}`}</span>
                        <span className="block text-xs text-muted">
                          {[e.runtime_min && `${e.runtime_min} min`, e.file_id == null && "no file"]
                            .filter(Boolean)
                            .join(" · ")}
                        </span>
                        {e.progress_seconds > 30 && !e.is_watched && e.duration_seconds > 0 && (
                          <span className="mt-1 block h-0.5 rounded bg-surface-2">
                            <span
                              className="block h-full rounded bg-accent"
                              style={{ width: `${Math.min(100, (e.progress_seconds / e.duration_seconds) * 100)}%` }}
                            />
                          </span>
                        )}
                      </span>
                      <PlayIcon className="size-5 shrink-0 text-accent" />
                    </button>
                    {e.file_id != null && (
                      <button
                        aria-label={e.is_watched ? "Mark unwatched" : "Mark watched"}
                        aria-pressed={e.is_watched}
                        onClick={() => watched.mutate({ fileId: e.file_id!, watched: !e.is_watched })}
                        className="grid size-11 shrink-0 place-items-center"
                      >
                        <CheckIcon className={`size-5 ${e.is_watched ? "text-success" : "text-muted"}`} />
                      </button>
                    )}
                  </li>
                ))}
            </ul>
          </div>
        )}

        <div>
          <label className="mb-1 block text-sm text-muted" htmlFor="notes">Notes</label>
          <textarea
            id="notes"
            value={notes ?? data.notes ?? ""}
            onChange={(e) => setNotes(e.target.value)}
            onBlur={() => {
              if (notes !== null && notes !== (data.notes ?? "")) {
                saveUser.mutate(
                  { rating: data.rating, notes, favorite: data.favorite },
                  { onSuccess: () => toast.success("Saved") },
                );
              }
            }}
            className="w-full rounded-panel bg-surface p-3 text-sm outline-none"
            rows={3}
          />
        </div>

        <div>
          <h2 className="mb-2 font-medium">Collections</h2>
          <div className="flex flex-wrap gap-2">
            {collections.data?.map((c) => {
              const on = data.collection_ids.includes(c.id);
              return (
                <button
                  key={c.id}
                  aria-pressed={on}
                  onClick={() =>
                    api.setCollectionItem(c.id, titleId, !on).then(() => {
                      qc.invalidateQueries({ queryKey: ["details", titleId] });
                      qc.invalidateQueries({ queryKey: ["collections"] });
                    })
                  }
                  className={`min-h-11 rounded-full px-4 text-sm ${on ? "bg-accent text-white" : "bg-surface text-muted"}`}
                >
                  {on ? "✓ " : "+ "}{c.name}
                </button>
              );
            })}
            {collections.data?.length === 0 && (
              <p className="text-sm text-muted">No collections yet — create one in the Collections tab.</p>
            )}
          </div>
        </div>

        <div>
          <button
            className="min-h-11 text-sm text-muted"
            aria-expanded={showFix}
            onClick={() => setFixOpen(!showFix)}
          >
            {showFix ? "▾" : "▸"} Wrong match? / Change match
          </button>
          {showFix && (
            <div className="mt-2">
              <div className="flex gap-2">
                <input
                  value={fixQuery}
                  onChange={(e) => setFixQuery(e.target.value)}
                  placeholder={t.title}
                  aria-label="Search TMDB"
                  className="min-h-11 min-w-0 flex-1 rounded-panel bg-surface px-3 text-sm outline-none"
                />
                <button
                  className="min-h-11 shrink-0 rounded-panel bg-accent px-4 text-sm text-white"
                  onClick={() =>
                    api.searchTmdb(t.kind, fixQuery || t.title).then(setHits, (e) =>
                      toast.error(`Search failed: ${e}`),
                    )
                  }
                >
                  Search TMDB
                </button>
              </div>
              <button
                className="mt-2 min-h-11 rounded-panel bg-surface px-4 text-sm"
                onClick={() =>
                  api.retryMatch(titleId).then(
                    () => toast.info("Retrying auto-match…"),
                    (e) => toast.error(`Retry failed: ${e}`),
                  )
                }
              >
                Retry auto-match
              </button>
              {hits.map((h) => (
                <button
                  key={h.id}
                  className="mt-2 block w-full rounded-panel bg-surface px-3 py-2 text-left text-sm"
                  onClick={() =>
                    api.fixMatch(titleId, h.id).then(
                      () => { setHits([]); invalidateDetails(); },
                      (e) => toast.error(`Fix match failed: ${e}`),
                    )
                  }
                >
                  <span className="font-medium">{h.title} ({h.year ?? "?"})</span>
                  {h.overview && (
                    <span className="mt-0.5 line-clamp-1 block text-xs text-muted">{h.overview}</span>
                  )}
                </button>
              ))}
            </div>
          )}
        </div>
      </div>
      <Sheet open={listOpen} onClose={() => setListOpen(false)} title="Add to list">
        <div className="flex flex-wrap gap-2">
          <button
            aria-pressed={data.watchlist}
            onClick={() =>
              api.setWatchlist(titleId, !data.watchlist).then(() => {
                invalidateDetails();
                qc.invalidateQueries({ queryKey: ["watchlist"] });
              })
            }
            className={`min-h-11 rounded-full px-4 text-sm ${data.watchlist ? "bg-gold font-medium text-black" : "bg-surface text-muted"}`}
          >
            {data.watchlist ? "✓ " : "+ "}Watchlist
          </button>
          {collections.data?.map((c) => {
            const on = data.collection_ids.includes(c.id);
            return (
              <button
                key={c.id}
                aria-pressed={on}
                onClick={() =>
                  api.setCollectionItem(c.id, titleId, !on).then(() => {
                    qc.invalidateQueries({ queryKey: ["details", titleId] });
                    qc.invalidateQueries({ queryKey: ["collections"] });
                  })
                }
                className={`min-h-11 rounded-full px-4 text-sm ${on ? "bg-accent text-white" : "bg-surface text-muted"}`}
              >
                {on ? "✓ " : "+ "}{c.name}
              </button>
            );
          })}
          {collections.data?.length === 0 && (
            <p className="text-sm text-muted">No collections yet — create one in the Collections tab.</p>
          )}
        </div>
      </Sheet>
    </div>
  );
}
