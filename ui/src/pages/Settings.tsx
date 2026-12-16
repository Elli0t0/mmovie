import { useEffect, useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { Link } from "react-router-dom";
import { getVersion } from "@tauri-apps/api/app";
import { androidApi, api, isAndroid } from "../api";
import { useJobs } from "../components/jobs";
import { toast } from "../components/toast";
import { folderLabel } from "../folderLabel";
import { EyeIcon, EyeOffIcon } from "../components/icons";

const inputClass =
  "h-12 w-full rounded-panel bg-surface px-3 text-sm outline-none";
const labelClass = "mb-1 block text-sm text-muted";
const btnClass =
  "min-h-11 rounded-panel bg-surface px-4 text-sm disabled:opacity-50";
const primaryClass =
  "min-h-11 rounded-panel bg-accent px-4 text-sm font-medium text-black disabled:opacity-50";

export default function Settings() {
  const qc = useQueryClient();
  const job = useJobs((s) => s.job);
  const [folder, setFolder] = useState("");
  const [showToken, setShowToken] = useState(false);
  const [showOmdb, setShowOmdb] = useState(false);
  const [confirmRemove, setConfirmRemove] = useState<number | null>(null);
  const libraries = useQuery({
    queryKey: ["libraries"],
    queryFn: api.listLibraries,
  });
  const stats = useQuery({ queryKey: ["stats"], queryFn: api.getStats });
  const unmatched = useQuery({
    queryKey: ["titles", "unmatched-count"],
    queryFn: () => api.listTitles({ unmatched: true, limit: 5000 }),
  });
  const hidden = useQuery({
    queryKey: ["hidden"],
    queryFn: api.listHiddenTitles,
  });
  const restoreHidden = (id: number) =>
    api.setTitleHidden(id, false).then(
      () => {
        qc.invalidateQueries({ queryKey: ["hidden"] });
        qc.invalidateQueries({ queryKey: ["titles"] });
        qc.invalidateQueries({ queryKey: ["home"] });
        qc.invalidateQueries({ queryKey: ["details"] });
        toast.success("Restored");
      },
      (e) => toast.error(`Restore failed: ${e}`),
    );
  const settings = useQuery({
    queryKey: ["settings"],
    queryFn: api.getSettings,
  });
  const health = useQuery({
    queryKey: ["health"],
    queryFn: api.libraryHealth,
  });
  const refreshMetadata = useMutation({
    mutationFn: api.refreshMetadata,
    onSuccess: () => toast.info("Refreshing metadata in background…"),
    onError: (e) => toast.error(String(e)),
  });
  const [token, setToken] = useState<string | null>(null);
  const [proxy, setProxy] = useState<string | null>(null);
  const [language, setLanguage] = useState<string | null>(null);
  const [playerPath, setPlayerPath] = useState<string | null>(null);
  const [omdbKey, setOmdbKey] = useState<string | null>(null);
  const [version, setVersion] = useState<string | null>(null);
  useEffect(() => {
    getVersion()
      .then(setVersion)
      .catch(() => setVersion(null));
  }, []);

  const invalidateLibrary = () => {
    qc.invalidateQueries({ queryKey: ["libraries"] });
    qc.invalidateQueries({ queryKey: ["titles"] });
    qc.invalidateQueries({ queryKey: ["home"] });
    qc.invalidateQueries({ queryKey: ["continue"] });
    qc.invalidateQueries({ queryKey: ["stats"] });
    qc.invalidateQueries({ queryKey: ["collections"] });
  };

  const addAndScan = useMutation({
    mutationFn: async (path?: string) => {
      const id = await api.addLibrary((path ?? folder).trim());
      return api.scanLibrary(id);
    },
    onSuccess: (s) => {
      setFolder("");
      toast.success(
        `Scan done: ${s.added} added, ${s.updated} updated, ${s.missing} missing.`,
      );
      invalidateLibrary();
    },
    onError: (e) => toast.error(String(e)),
  });

  const chooseFolder = useMutation({
    mutationFn: async () => {
      const { uri } = await androidApi.pickFolder();
      const id = await api.addLibrary(uri);
      const { files } = await androidApi.listVideos(uri);
      return androidApi.scanEntries(id, files);
    },
    onSuccess: (s) => {
      toast.success(
        `Scan done: ${s.added} added, ${s.updated} updated, ${s.missing} missing.`,
      );
      invalidateLibrary();
    },
    onError: (e) => toast.error(String(e)),
  });

  const rescan = useMutation({
    mutationFn: async (l: { id: number; location: string }) => {
      if (isAndroid) {
        const { files } = await androidApi.listVideos(l.location);
        return androidApi.scanEntries(l.id, files);
      }
      return api.scanLibrary(l.id);
    },
    onSuccess: () => {
      toast.success("Rescan done.");
      invalidateLibrary();
    },
    onError: (e) => toast.error(String(e)),
  });

  const remove = useMutation({
    mutationFn: (id: number) => api.removeLibrary(id),
    onSuccess: () => {
      setConfirmRemove(null);
      toast.success("Library removed.");
      invalidateLibrary();
    },
    onError: (e) => toast.error(String(e)),
  });

  const dirty =
    settings.data != null &&
    ((token != null && token !== (settings.data.tmdb_token ?? "")) ||
      (omdbKey != null && omdbKey !== (settings.data.omdb_api_key ?? "")) ||
      (proxy != null && proxy !== (settings.data.proxy_url ?? "")) ||
      (language != null && language !== (settings.data.tmdb_language ?? "en-US")) ||
      (playerPath != null && playerPath !== (settings.data.player_linux_path ?? "")));
  const resetForm = () => {
    setToken(null); setOmdbKey(null); setProxy(null);
    setLanguage(null); setPlayerPath(null);
  };

  const save = useMutation({
    mutationFn: () =>
      api.setSettings({
        tmdb_token: token ?? settings.data?.tmdb_token ?? "",
        proxy_url: proxy ?? settings.data?.proxy_url ?? "",
        tmdb_language: language ?? settings.data?.tmdb_language ?? "en-US",
        player_linux_path:
          playerPath ?? settings.data?.player_linux_path ?? "",
        omdb_api_key: omdbKey ?? settings.data?.omdb_api_key ?? "",
      }),
    onSuccess: () => {
      toast.success("Settings saved.");
      resetForm();
      qc.invalidateQueries({ queryKey: ["settings"] });
    },
    onError: (e) => toast.error(String(e)),
  });

  const test = useMutation({
    mutationFn: api.testTmdb,
    onSuccess: (msg) => toast.success(msg),
    onError: (e) => toast.error(String(e)),
  });

  const fetchPosters = useMutation({
    mutationFn: api.fetchMetadata,
    onSuccess: () => toast.info("Fetching posters in background…"),
    onError: (e) => toast.error(String(e)),
  });

  const clearCache = useMutation({
    mutationFn: api.clearCache,
    onSuccess: () => {
      toast.success("Image cache cleared.");
      qc.invalidateQueries({ queryKey: ["stats"] });
      qc.invalidateQueries({ queryKey: ["titles"] });
      qc.invalidateQueries({ queryKey: ["home"] });
    },
    onError: (e) => toast.error(String(e)),
  });

  return (
    <div className="mx-auto max-w-2xl space-y-6 p-4 sm:p-6">
      <h1 className="t-page">Settings</h1>

      {job && (
        <p role="status" className="text-sm text-muted">
          {job.label}… {job.done}/{job.total}
        </p>
      )}

      <section className="rounded-[14px] bg-white/[.04] p-4">
        <h2 className="t-eyebrow mb-3">Library folders</h2>
        {libraries.data?.map((l) => {
          const { name, sub } = folderLabel(l.location);
          const scanning = rescan.isPending && rescan.variables?.id === l.id;
          return (
            <div
              key={l.id}
              className="mb-2 rounded-panel bg-surface px-3 py-2"
            >
              <div className="min-w-0">
                <p className="truncate text-sm font-medium">{name}</p>
                <p className="truncate text-xs text-muted">{sub}</p>
              </div>
              <div className="mt-2 flex gap-2">
                <button
                  className="min-h-11 flex-1 rounded-panel bg-surface-2 px-3 text-sm disabled:opacity-50"
                  disabled={scanning}
                  onClick={() => rescan.mutate(l)}
                >
                  {scanning ? "Scanning…" : "Rescan"}
                </button>
                <button
                  className="min-h-11 flex-1 rounded-panel bg-surface-2 px-3 text-sm text-danger disabled:opacity-50"
                  disabled={remove.isPending}
                  onClick={() => {
                    if (confirmRemove === l.id) remove.mutate(l.id);
                    else setConfirmRemove(l.id);
                  }}
                >
                  {confirmRemove === l.id
                    ? "Tap again to remove"
                    : "Remove"}
                </button>
              </div>
            </div>
          );
        })}
        {isAndroid ? (
          <button
            className={primaryClass}
            disabled={chooseFolder.isPending}
            onClick={() => chooseFolder.mutate()}
          >
            {chooseFolder.isPending ? "Scanning…" : "Choose folder"}
          </button>
        ) : (
          <div className="space-y-2">
          <button
            className={primaryClass}
            disabled={addAndScan.isPending}
            onClick={async () => {
              const { open } = await import("@tauri-apps/plugin-dialog");
              const picked = await open({ directory: true, multiple: false });
              if (typeof picked === "string") addAndScan.mutate(picked);
            }}
          >
            {addAndScan.isPending ? "Scanning…" : "Choose folder"}
          </button>
          <form
            className="flex gap-2"
            onSubmit={(e) => {
              e.preventDefault();
              if (folder.trim()) addAndScan.mutate();
            }}
          >
            <input
              value={folder}
              onChange={(e) => setFolder(e.target.value)}
              placeholder="~/Videos"
              aria-label="Library folder path"
              className="h-12 min-w-0 flex-1 rounded-panel bg-surface px-3 text-sm outline-none"
            />
            <button
              type="submit"
              className={`${primaryClass} shrink-0`}
              disabled={!folder.trim() || addAndScan.isPending}
            >
              {addAndScan.isPending ? "Scanning…" : "Add & scan"}
            </button>
          </form>
          </div>
        )}
      </section>

      <section className="rounded-[14px] bg-white/[.04] p-4">
        <h2 className="t-eyebrow mb-3">Metadata</h2>
        <form
          onSubmit={(e) => {
            e.preventDefault();
            save.mutate();
          }}
        >
          <label htmlFor="tmdb-token" className={labelClass}>
            API Read Access Token
          </label>
          <div className="mb-3 flex gap-2">
            <input
              id="tmdb-token"
              type={showToken ? "text" : "password"}
              value={token ?? settings.data?.tmdb_token ?? ""}
              onChange={(e) => setToken(e.target.value)}
              className="h-12 min-w-0 flex-1 rounded-panel bg-surface px-3 text-sm outline-none"
            />
            <button
              type="button"
              aria-label={showToken ? "Hide token" : "Show token"}
              className="grid size-12 shrink-0 place-items-center rounded-panel bg-surface text-muted"
              onClick={() => setShowToken((v) => !v)}
            >
              {showToken ? <EyeOffIcon className="size-5" /> : <EyeIcon className="size-5" />}
            </button>
          </div>
          <label htmlFor="omdb-key" className={labelClass}>
            OMDb API key for IMDb ratings (free at omdbapi.com)
          </label>
          <div className="mb-3 flex gap-2">
            <input
              id="omdb-key"
              type={showOmdb ? "text" : "password"}
              value={omdbKey ?? settings.data?.omdb_api_key ?? ""}
              onChange={(e) => setOmdbKey(e.target.value)}
              placeholder="Paste key, Save, then Fetch posters"
              className="h-12 min-w-0 flex-1 rounded-panel bg-surface px-3 text-sm outline-none"
            />
            <button
              type="button"
              aria-label={showOmdb ? "Hide OMDb key" : "Show OMDb key"}
              className="grid size-12 shrink-0 place-items-center rounded-panel bg-surface text-muted"
              onClick={() => setShowOmdb((v) => !v)}
            >
              {showOmdb ? <EyeOffIcon className="size-5" /> : <EyeIcon className="size-5" />}
            </button>
          </div>
          <label htmlFor="tmdb-proxy" className={labelClass}>
            Proxy URL (optional, e.g. socks5h://127.0.0.1:1080)
          </label>
          <input
            id="tmdb-proxy"
            value={proxy ?? settings.data?.proxy_url ?? ""}
            onChange={(e) => setProxy(e.target.value)}
            className={`${inputClass} mb-3`}
          />
          <label htmlFor="tmdb-language" className={labelClass}>
            TMDB language (e.g. en-US, fa-IR)
          </label>
          <input
            id="tmdb-language"
            value={language ?? settings.data?.tmdb_language ?? "en-US"}
            onChange={(e) => setLanguage(e.target.value)}
            className={`${inputClass} mb-3`}
          />
          {!isAndroid && (
            <>
              <label htmlFor="player-path" className={labelClass}>
                Linux player path (default: mpv)
              </label>
              <input
                id="player-path"
                value={playerPath ?? settings.data?.player_linux_path ?? ""}
                onChange={(e) => setPlayerPath(e.target.value)}
                placeholder="mpv"
                className={`${inputClass} mb-3`}
              />
            </>
          )}
          {dirty && (
            <div className="sticky bottom-0 -mx-4 mt-4 flex items-center justify-end gap-2 border-t border-border bg-bg px-4 py-3">
              <button type="button" className="btn-ghost" onClick={resetForm}>
                Discard
              </button>
              <button type="submit" className="btn-primary" disabled={save.isPending}>
                {save.isPending ? "Saving…" : "Save"}
              </button>
            </div>
          )}
        </form>
        <div className="mt-3 flex flex-wrap gap-2">
          <button
            className={btnClass}
            disabled={test.isPending}
            onClick={() => test.mutate()}
          >
            {test.isPending ? "Testing…" : "Test connection"}
          </button>
          <button
            className={btnClass}
            disabled={fetchPosters.isPending}
            onClick={() => fetchPosters.mutate()}
          >
            {fetchPosters.isPending ? "Fetching…" : "Fetch posters"}
          </button>
        </div>
      </section>

      <section className="rounded-[14px] bg-white/[.04] p-4">
        <h2 className="t-eyebrow mb-3">Appearance</h2>
        <div className="flex items-center justify-between gap-3">
          <div className="min-w-0">
            <p className="text-sm font-medium">Poster colour glow</p>
            <p className="text-xs text-muted">A soft tint from the poster on the title page. Off keeps every page neutral.</p>
          </div>
          <div className="flex shrink-0 gap-1" role="group" aria-label="Poster colour glow">
            {(["off", "subtle"] as const).map((mode) => {
              const on = (settings.data?.poster_glow === "subtle" ? "subtle" : "off") === mode;
              return (
                <button key={mode} aria-pressed={on}
                  className={`min-h-11 rounded-full px-4 text-sm capitalize ${on ? "bg-accent font-medium text-black" : "bg-surface text-muted"}`}
                  onClick={() =>
                    api.setSettings({ poster_glow: mode }).then(
                      () => qc.invalidateQueries({ queryKey: ["settings"] }),
                      (e) => toast.error(String(e)),
                    )}>
                  {mode}
                </button>
              );
            })}
          </div>
        </div>
        <div className="mt-4 flex items-center justify-between gap-3">
          <div className="min-w-0">
            <p className="text-sm font-medium">Episode thumbnails</p>
            <p className="text-xs text-muted">Download episode stills when you open a season. Off shows number tiles only.</p>
          </div>
          <div className="flex shrink-0 gap-1" role="group" aria-label="Episode thumbnails">
            {([["on", "On"], ["off", "Off"]] as const).map(([mode, label]) => {
              const on = (settings.data?.episode_stills === "off" ? "off" : "on") === mode;
              return (
                <button key={mode} aria-pressed={on}
                  className={`min-h-11 rounded-full px-4 text-sm ${on ? "bg-accent font-medium text-black" : "bg-surface text-muted"}`}
                  onClick={() =>
                    api.setSettings({ episode_stills: mode }).then(
                      () => qc.invalidateQueries({ queryKey: ["settings"] }),
                      (e) => toast.error(String(e)),
                    )}>
                  {label}
                </button>
              );
            })}
          </div>
        </div>
      </section>

      <section className="rounded-[14px] bg-white/[.04] p-4">
        <h2 className="t-eyebrow mb-3">Player</h2>
        <select
          aria-label="Android player"
          className="min-h-11 rounded-panel bg-surface px-3 text-sm"
          value={settings.data?.player_android_package ?? ""}
          onChange={(e) =>
            api
              .setSettings({ player_android_package: e.target.value })
              .then(() => {
                toast.info("Saved");
                qc.invalidateQueries({ queryKey: ["settings"] });
              })
              .catch((err) => toast.error(String(err)))
          }
        >
          <option value="">System chooser</option>
          <option value="is.xyz.mpv">mpv-android</option>
          <option value="com.mxtech.videoplayer.ad">MX Player</option>
          <option value="com.mxtech.videoplayer.pro">MX Player Pro</option>
          <option value="org.videolan.vlc">VLC</option>
        </select>
      </section>

      <section className="rounded-[14px] bg-white/[.04] p-4">
        <h2 className="t-eyebrow mb-3">Data</h2>
        {stats.data && (
          <>
            <div className="grid grid-cols-2 gap-2">
              {(
                [
                  ["Movies", stats.data.movies],
                  ["Series", stats.data.series],
                  ["Episodes", stats.data.episodes],
                  ["Watched", stats.data.watched],
                ] as const
              ).map(([label, value]) => (
                <div key={label} className="rounded-panel bg-surface px-3 py-3">
                  <p className="text-lg font-semibold">{value}</p>
                  <p className="text-xs text-muted">{label}</p>
                </div>
              ))}
            </div>
            <p className="mt-3 text-sm">
              <Link to="/library?unmatched=1" className="text-accent">
                Unmatched: {unmatched.data?.length ?? "…"}
              </Link>
            </p>
            <p className="mt-2 text-sm text-muted">
              Image cache {(stats.data.cache_bytes / 1048576).toFixed(1)} MB
            </p>
          </>
        )}
        <p className="mt-4 text-sm font-medium">
          Hidden titles ({hidden.data?.length ?? "…"})
        </p>
        {hidden.data?.map((t) => (
          <div key={t.id} className="mt-2 flex items-center justify-between gap-2 rounded-panel bg-surface px-3 py-2">
            <span className="min-w-0 truncate text-sm">{t.title}</span>
            <button className={btnClass} onClick={() => restoreHidden(t.id)}>
              Restore
            </button>
          </div>
        ))}
        {hidden.data?.length === 0 && (
          <p className="mt-1 text-sm text-muted">None hidden.</p>
        )}
        <button
          className={`${btnClass} mt-2`}
          disabled={clearCache.isPending}
          onClick={() => clearCache.mutate()}
        >
          Clear image cache
        </button>
      </section>

      <section className="rounded-[14px] bg-white/[.04] p-4">
        <details>
          <summary className="t-eyebrow cursor-pointer">Diagnostics</summary>
          {health.data ? (
            <>
              <div className="mt-3 grid grid-cols-2 gap-2">
                {(
                  [
                    ["Total", health.data.total],
                    ["Matched", health.data.matched],
                    ["Missing year", health.data.year_null],
                    ["Missing release date", health.data.release_date_null],
                    ["Missing poster", health.data.poster_null],
                    ["Missing IMDb id", health.data.imdb_null],
                    ["Hidden", health.data.hidden],
                    ["Not found", health.data.not_found],
                  ] as const
                ).map(([label, value]) => (
                  <div key={label} className="rounded-panel bg-surface px-3 py-3">
                    <p className="text-lg font-semibold">{value}</p>
                    <p className="text-xs text-muted">{label}</p>
                  </div>
                ))}
              </div>
              <p className="mt-3 text-sm text-muted">
                {health.data.last_repair_at
                  ? `Last repair: ${health.data.last_repair_repaired ?? 0} repaired, ` +
                    `${health.data.last_repair_failed ?? 0} failed, ` +
                    new Date(health.data.last_repair_at * 1000).toLocaleString()
                  : "No repair run yet."}
              </p>
            </>
          ) : (
            <p className="mt-3 text-sm text-muted">Loading…</p>
          )}
          <button
            className={`${btnClass} mt-3`}
            disabled={refreshMetadata.isPending}
            onClick={() => refreshMetadata.mutate()}
          >
            {refreshMetadata.isPending ? "Refreshing…" : "Refresh metadata now"}
          </button>
        </details>
      </section>

      <section className="rounded-[14px] bg-white/[.04] p-4">
        <h2 className="t-eyebrow mb-3">About</h2>
        {version && <p className="mb-1 text-sm text-muted">mmovie {version}</p>}
        <p className="text-sm text-muted">
          This product uses the TMDB API but is not endorsed or certified by
          TMDB.
        </p>
      </section>
    </div>
  );
}
