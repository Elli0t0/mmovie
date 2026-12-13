import { useEffect, useState } from "react";
import { useParams } from "react-router-dom";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { androidPlay, api, imageUrl, isAndroid, type TmdbHit } from "../api";

async function playAndroid(fileId: number, progressSeconds: number) {
  const [location, settings] = await Promise.all([
    androidPlay.fileLocation(fileId),
    api.getSettings(),
  ]);
  await androidPlay.play(
    location,
    settings.player_android_package ?? "",
    Math.max(0, progressSeconds - 5) * 1000,
  );
  if (window.confirm("Mark as watched?")) {
    await api.setFileWatched(fileId, true);
  }
}

export default function Details() {
  const { id } = useParams();
  const titleId = Number(id);
  const qc = useQueryClient();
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

  useEffect(() => {
    imageUrl(data?.title.backdrop_path ?? null).then(setBackdrop);
    imageUrl(data?.title.poster_path ?? null).then(setPoster);
  }, [data?.title.backdrop_path, data?.title.poster_path]);

  const invalidate = () => qc.invalidateQueries();
  const saveUser = useMutation({
    mutationFn: (v: { rating: number | null; notes: string | null; favorite: boolean }) =>
      api.setUserData(titleId, v.rating, v.notes, v.favorite),
    onSuccess: invalidate,
  });
  const watched = useMutation({
    mutationFn: (v: { fileId: number; watched: boolean }) =>
      api.setFileWatched(v.fileId, v.watched),
    onSuccess: invalidate,
  });

  if (!data) return <p className="p-6 text-muted">Loading…</p>;
  const t = data.title;
  const genres: string[] = t.genres ? JSON.parse(t.genres) : [];
  const cast: { name: string; character: string | null }[] = t.cast_json
    ? JSON.parse(t.cast_json)
    : [];

  return (
    <div>
      {backdrop && (
        <div className="relative h-56 bg-surface sm:h-72">
          <img src={backdrop} alt="" className="h-full w-full object-cover" />
          <div className="absolute inset-0 bg-gradient-to-t from-bg to-transparent" />
        </div>
      )}
      <div className="flex gap-6 px-6">
        {poster && (
          <img src={poster} alt={t.title} className="-mt-24 w-40 rounded-card" />
        )}
        <div className="min-w-0 pt-4">
          <h1 className="text-2xl font-semibold">
            {t.title} {t.year ? <span className="text-muted">({t.year})</span> : null}
          </h1>
          <p className="text-sm text-muted">
            {genres.join(", ")}
            {t.runtime_min ? ` · ${t.runtime_min} min` : ""}
            {t.tmdb_rating ? ` · TMDB ★ ${t.tmdb_rating.toFixed(1)}` : ""}
          </p>
          {t.tagline && <p className="mt-1 italic text-muted">{t.tagline}</p>}
          <div className="mt-3 flex flex-wrap items-center gap-2">
            <button
              className="min-h-11 whitespace-nowrap rounded-panel bg-surface px-4 py-2 text-sm"
              onClick={() =>
                saveUser.mutate({
                  rating: data.rating,
                  notes: data.notes,
                  favorite: !data.favorite,
                })
              }
            >
              {data.favorite ? "★ Favorite" : "☆ Favorite"}
            </button>
            {data.file_id != null && (
              <button
                className="min-h-11 whitespace-nowrap rounded-panel bg-accent px-5 py-2 text-sm text-white"
                onClick={() => isAndroid ? void playAndroid(data.file_id!, data.progress_seconds) : api.playFile(data.file_id!)}
              >
                {data.progress_seconds > 30 && !data.is_watched ? "▶ Resume" : "▶ Play"}
              </button>
            )}
            {data.file_id != null && (
              <button
                className="min-h-11 whitespace-nowrap rounded-panel bg-surface px-4 py-2 text-sm"
                onClick={() =>
                  watched.mutate({ fileId: data.file_id!, watched: !data.is_watched })
                }
              >
                {data.is_watched ? "Mark unwatched" : "Mark watched"}
              </button>
            )}
            <span className="ml-1 whitespace-nowrap text-sm text-muted">My rating:</span>
            {[1, 2, 3, 4, 5].map((s) => (
              <button
                key={s}
                className={(data.rating ?? 0) >= s * 2 ? "text-accent" : "text-muted"}
                onClick={() =>
                  saveUser.mutate({
                    rating: s * 2,
                    notes: data.notes,
                    favorite: data.favorite,
                  })
                }
              >
                ★
              </button>
            ))}
          </div>
        </div>
      </div>

      <div className="max-w-3xl space-y-6 p-6">
        {t.overview && <p>{t.overview}</p>}
        {cast.length > 0 && (
          <p className="text-sm text-muted">
            Cast: {cast.slice(0, 10).map((c) => c.name).join(", ")}
          </p>
        )}

        <div>
          <label className="mb-1 block text-sm text-muted">Notes</label>
          <textarea
            value={notes ?? data.notes ?? ""}
            onChange={(e) => setNotes(e.target.value)}
            onBlur={() =>
              saveUser.mutate({
                rating: data.rating,
                notes: notes ?? data.notes,
                favorite: data.favorite,
              })
            }
            className="w-full rounded-panel bg-surface p-3 text-sm outline-none"
            rows={3}
          />
        </div>

        <div>
          <h2 className="mb-2 font-medium">Collections</h2>
          {collections.data?.map((c) => (
            <label key={c.id} className="mr-4 text-sm">
              <input
                type="checkbox"
                checked={data.collection_ids.includes(c.id)}
                onChange={(e) =>
                  api
                    .setCollectionItem(c.id, titleId, e.target.checked)
                    .then(invalidate)
                }
              />{" "}
              {c.name}
            </label>
          ))}
        </div>

        {t.match_status !== "matched" && t.match_status !== "manual" && (
          <div>
            <h2 className="mb-2 font-medium">Fix match</h2>
            <div className="flex gap-2">
              <input
                value={fixQuery}
                onChange={(e) => setFixQuery(e.target.value)}
                placeholder={t.title}
                className="rounded-panel bg-surface px-3 py-2 text-sm outline-none"
              />
              <button
                className="rounded-panel bg-accent px-4 py-2 text-sm text-white"
                onClick={() =>
                  api.searchTmdb(t.kind, fixQuery || t.title).then(setHits)
                }
              >
                Search TMDB
              </button>
            </div>
            {hits.map((h) => (
              <button
                key={h.id}
                className="mt-2 block rounded-panel bg-surface px-3 py-2 text-sm"
                onClick={() => api.fixMatch(titleId, h.id).then(invalidate)}
              >
                {h.title} ({h.year ?? "?"})
              </button>
            ))}
          </div>
        )}

        {data.episodes.length > 0 && (
          <div>
            <h2 className="mb-2 font-medium">Episodes</h2>
            {data.episodes.map((e) => (
              <div
                key={e.id}
                className="flex items-center justify-between border-b border-border py-2 text-sm"
              >
                <span>
                  S{String(e.season).padStart(2, "0")}E
                  {String(e.episode).padStart(2, "0")} {e.name ?? ""}
                  {e.file_id == null && <span className="text-muted"> (no file)</span>}
                </span>
                {e.file_id != null && (
                  <button
                    className="text-accent"
                    onClick={() => isAndroid ? void playAndroid(e.file_id!, e.progress_seconds ?? 0) : api.playFile(e.file_id!)}
                  >
                    ▶
                  </button>
                )}
                {e.file_id != null && (
                  <button
                    className={e.is_watched ? "text-success" : "text-muted"}
                    onClick={() =>
                      watched.mutate({ fileId: e.file_id!, watched: !e.is_watched })
                    }
                  >
                    {e.is_watched ? "✓ watched" : "mark watched"}
                  </button>
                )}
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
