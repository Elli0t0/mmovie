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

type Palette = {
  page: string;
  heroFade: string;
  accent: string;
  accentText: string;
  soft: string;
  card: string;
  border: string;
  chip: string;
  glow: string;
};

/**
 * Full-page palette from the poster's dominant color: saturation is
 * boosted and lightness pinned to dark, rich stops so the whole page
 * (not just a top strip) is washed in the poster color while text
 * stays readable. Falls back to the app accent when unknown.
 */
function ambientPalette(hex: string | null): Palette {
  const valid = hex && /^#[0-9a-f]{6}$/i.test(hex) ? hex : "#5b8cff";
  const n = parseInt(valid.slice(1), 16);
  const [r, g, b] = [(n >> 16) & 255, (n >> 8) & 255, n & 255].map((v) => v / 255);
  const max = Math.max(r, g, b);
  const min = Math.min(r, g, b);
  const l0 = (max + min) / 2;
  const d = max - min;
  let h = 0;
  if (d > 0) {
    if (max === r) h = ((g - b) / d) % 6;
    else if (max === g) h = (b - r) / d + 2;
    else h = (r - g) / d + 4;
    h *= 60;
    if (h < 0) h += 360;
  }
  const s0 = d === 0 ? 0 : d / (1 - Math.abs(2 * l0 - 1));
  // Near-grey posters stay neutral instead of inventing a hue.
  const sat = s0 < 0.08 ? 14 : Math.min(92, Math.max(38, s0 * 130 + 18));
  const hsl = (l: number, a = 1, s = sat) =>
    `hsla(${h.toFixed(0)}, ${s.toFixed(0)}%, ${l}%, ${a})`;
  // Accent lightness/saturation -> readable text on the Play button.
  const accentLum = 0.62 * (1 - (sat / 100) * 0.35);
  return {
    page:
      `radial-gradient(130% 55% at 50% -5%, ${hsl(42, 0.55)} 0%, transparent 60%), ` +
      `linear-gradient(180deg, ${hsl(30)} 0px, ${hsl(21)} 560px, ${hsl(12)} 1200px, ${hsl(7)} 100%)`,
    heroFade: `linear-gradient(180deg, transparent 25%, ${hsl(24, 0.55)} 62%, ${hsl(27)} 100%)`,
    accent: hsl(60, 1, Math.min(95, sat + 8)),
    accentText: accentLum > 0.52 && h > 35 && h < 95 ? "#141005" : "#ffffff",
    soft: hsl(68, 1, Math.min(95, sat + 5)),
    card: hsl(24, 0.42),
    border: hsl(58, 0.38),
    chip: hsl(34, 0.5),
    glow: hsl(50, 0.55),
  };
}

type CastMember = { name: string; character: string | null; profile?: string | null };

function CastAvatar({ member, palette }: { member: CastMember; palette: Palette }) {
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
    <div
      className="mx-auto grid size-14 place-items-center rounded-full text-sm font-semibold"
      style={{ backgroundColor: palette.chip, color: palette.soft }}
    >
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

  const pal = ambientPalette(t.ambient_rgb);
  const cardStyle = { backgroundColor: pal.card, borderColor: pal.border };
  const chipStyle = { backgroundColor: pal.chip, borderColor: pal.border };
  const accentBtn = {
    backgroundImage: `linear-gradient(135deg, ${pal.accent}, ${pal.chip})`,
    color: pal.accentText,
  };
  return (
    <div className="min-h-full" style={{ backgroundImage: pal.page }}>
      {backButton}
      {backdrop && (
        <div className="relative h-[52dvh] min-h-[320px] overflow-hidden bg-surface sm:h-[60dvh]">
          <img src={backdrop} alt="" className="absolute inset-0 h-full w-full object-cover" />
          <div className="absolute inset-0" style={{ backgroundImage: pal.heroFade }} />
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
            style={{ boxShadow: `0 18px 44px -10px ${pal.glow}` }}
          >
            <img src={poster} alt={t.title} className="absolute inset-0 h-full w-full object-cover" />
          </div>
        )}
        <div className="min-w-0 flex-1 pt-4">
          {t.tagline && (
            <p className="break-words text-[10px] uppercase leading-relaxed tracking-[0.22em]" style={{ color: pal.soft }}>{t.tagline}</p>
          )}
          <h1 className="break-words text-[26px] font-light uppercase leading-[1.15] tracking-[0.08em] [overflow-wrap:anywhere] sm:text-4xl">{t.title}</h1>
          <p className="mt-1 text-sm text-white/70">
            {[t.year, t.runtime_min ? `${t.runtime_min} min` : null]
              .filter(Boolean)
              .join(" | ")}
          </p>
          {(t.imdb_rating != null && t.imdb_rating > 0) || t.tmdb_rating != null ? (
            <div className="mt-2 flex flex-wrap gap-1.5">
              {t.imdb_rating != null && t.imdb_rating > 0 && (
                <span className="rounded-md bg-[#f5c518] px-2 py-1 text-xs font-bold leading-none text-black">
                  IMDb ★ {t.imdb_rating.toFixed(1)}
                </span>
              )}
              {t.tmdb_rating != null && (
                <span
                  className="rounded-md border px-2 py-1 text-xs font-semibold leading-none"
                  style={{ ...chipStyle, color: pal.soft }}
                >
                  TMDB ★ {t.tmdb_rating.toFixed(1)}
                </span>
              )}
            </div>
          ) : null}
          {genres.length > 0 && (
            <div className="mt-2 flex flex-wrap gap-1.5">
              {genres.map((g) => (
                <span key={g} className="rounded-full border px-3 py-1 text-xs" style={chipStyle}>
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
                    className="flex min-h-11 flex-1 items-center justify-center gap-2 whitespace-nowrap rounded-panel px-5 text-sm font-semibold"
                    style={accentBtn}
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
                    className="flex min-h-11 flex-1 items-center justify-center gap-2 whitespace-nowrap rounded-panel px-5 text-sm font-semibold"
                    style={accentBtn}
                    onClick={() => void play(data.file_id!, data.progress_seconds)}
                  >
                    <PlayIcon className="size-5" />
                    {data.progress_seconds > 30 && !data.is_watched ? "Resume" : "Play"}
                  </button>
                )}
            <button
              aria-label={data.favorite ? "Remove from favorites" : "Add to favorites"}
              aria-pressed={data.favorite}
              className={`grid size-11 shrink-0 place-items-center rounded-panel border ${data.favorite ? "text-danger" : "text-white/80"}`}
              style={cardStyle}
              onClick={() =>
                saveUser.mutate({ rating: data.rating, notes: data.notes, favorite: !data.favorite })
              }
            >
              <HeartIcon className="size-6" />
            </button>
            <button
              className="min-h-11 shrink-0 whitespace-nowrap rounded-full border px-4 text-sm"
              style={data.watchlist ? accentBtn : chipStyle}
              onClick={() => setListOpen(true)}
            >
              {data.watchlist ? "✓ Watchlist" : "+ Watchlist"}
            </button>
            {!isSeries && data.file_id != null && (
              <button
                className="min-h-11 shrink-0 whitespace-nowrap rounded-panel border px-4 text-sm"
                style={cardStyle}
                onClick={() => watched.mutate({ fileId: data.file_id!, watched: !data.is_watched })}
              >
                {data.is_watched ? "Mark unwatched" : "Mark watched"}
              </button>
            )}
          </div>
          <div className="mt-3 flex items-center gap-2">
            <span className="text-sm text-white/70">My rating</span>
            <RatingStars
              value={data.rating}
              onChange={(rating) =>
                saveUser.mutate({ rating, notes: data.notes, favorite: data.favorite })
              }
            />
          </div>
        </div>

        {t.overview && (
          <div className="rounded-panel border p-4" style={cardStyle}>
            <p className={overviewOpen ? "" : "line-clamp-4"}>{t.overview}</p>
            {t.overview.length > 280 && (
              <button className="mt-1 min-h-11 text-sm font-medium" style={{ color: pal.soft }} onClick={() => setOverviewOpen(!overviewOpen)}>
                {overviewOpen ? "Less" : "More"}
              </button>
            )}
          </div>
        )}
        {cast.length > 0 && (
          <div className="rounded-panel border p-4" style={cardStyle}>
            <h2 className="mb-3 flex items-center gap-2 text-xs font-semibold uppercase tracking-[0.25em]">
              <span className="h-3.5 w-1 rounded" style={{ backgroundColor: pal.accent }} />
              Cast
            </h2>
            <div className="flex gap-3 overflow-x-auto pb-1">
              {cast.slice(0, 15).map((c) => (
                <div key={`${c.name}-${c.profile ?? ""}`} className="w-20 shrink-0 text-center">
                  <CastAvatar member={c} palette={pal} />
                  <p className="mt-1 line-clamp-2 text-xs leading-tight">{c.name}</p>
                  {c.character && <p className="line-clamp-1 text-[11px] text-muted">{c.character}</p>}
                </div>
              ))}
            </div>
          </div>
        )}

        {data.episodes.length > 0 && (
          <div className="rounded-panel border p-4" style={cardStyle}>
            <div className="mb-2 flex items-center justify-between gap-2">
              <h2 className="flex items-center gap-2 text-xs font-semibold uppercase tracking-[0.25em]">
                <span className="h-3.5 w-1 rounded" style={{ backgroundColor: pal.accent }} />
                Episodes
              </h2>
              <button
                className="min-h-11 px-2 text-sm font-medium" style={{ color: pal.soft }}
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
                    className="min-h-11 shrink-0 rounded-full border px-4 text-sm"
                    style={season === s ? accentBtn : chipStyle}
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
                  <li key={e.id} className="flex items-center gap-1 border-b" style={{ borderColor: pal.border }}>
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
                              className="block h-full rounded"
                              style={{
                                width: `${Math.min(100, (e.progress_seconds / e.duration_seconds) * 100)}%`,
                                backgroundColor: pal.accent,
                              }}
                            />
                          </span>
                        )}
                      </span>
                      <PlayIcon className="size-5 shrink-0" />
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

        <div className="rounded-panel border p-4" style={cardStyle}>
          <label className="mb-2 flex items-center gap-2 text-xs font-semibold uppercase tracking-[0.25em]" htmlFor="notes">
            <span className="h-3.5 w-1 rounded" style={{ backgroundColor: pal.accent }} />
            Notes
          </label>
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
            className="w-full rounded-panel border p-3 text-sm outline-none" style={chipStyle}
            rows={3}
          />
        </div>

        <div className="rounded-panel border p-4" style={cardStyle}>
          <h2 className="mb-3 flex items-center gap-2 text-xs font-semibold uppercase tracking-[0.25em]">
            <span className="h-3.5 w-1 rounded" style={{ backgroundColor: pal.accent }} />
            Collections
          </h2>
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
                  className="min-h-11 rounded-full border px-4 text-sm"
                  style={on ? accentBtn : chipStyle}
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

        <div className="rounded-panel border p-4" style={cardStyle}>
          <button
            className="min-h-11 text-sm text-white/70"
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
                  className="min-h-11 min-w-0 flex-1 rounded-panel border px-3 text-sm outline-none" style={chipStyle}
                />
                <button
                  className="min-h-11 shrink-0 rounded-panel px-4 text-sm font-semibold"
                  style={accentBtn}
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
                className="mt-2 min-h-11 rounded-panel border px-4 text-sm" style={chipStyle}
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
                  className="mt-2 block w-full rounded-panel border px-3 py-2 text-left text-sm" style={chipStyle}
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
                className="min-h-11 rounded-full border px-4 text-sm"
                  style={on ? accentBtn : chipStyle}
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
