import { useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { androidApi, api, isAndroid } from "../api";

export default function Settings() {
  const qc = useQueryClient();
  const [folder, setFolder] = useState("");
  const [message, setMessage] = useState("");
  const libraries = useQuery({
    queryKey: ["libraries"],
    queryFn: api.listLibraries,
  });
  const stats = useQuery({ queryKey: ["stats"], queryFn: api.getStats });
  const settings = useQuery({
    queryKey: ["settings"],
    queryFn: api.getSettings,
  });
  const [token, setToken] = useState<string | null>(null);
  const [proxy, setProxy] = useState<string | null>(null);
  const [language, setLanguage] = useState<string | null>(null);
  const [playerPath, setPlayerPath] = useState<string | null>(null);

  const addAndScan = useMutation({
    mutationFn: async () => {
      const id = await api.addLibrary(folder.trim());
      return api.scanLibrary(id);
    },
    onSuccess: (stats) => {
      setMessage(
        `Scan done: ${stats.added} added, ${stats.updated} updated, ${stats.missing} missing. Metadata fetching in background.`,
      );
      qc.invalidateQueries();
    },
    onError: (e) => setMessage(String(e)),
  });

  const chooseFolder = useMutation({
    mutationFn: async () => {
      const { uri } = await androidApi.pickFolder();
      const id = await api.addLibrary(uri);
      const { files } = await androidApi.listVideos(uri);
      return androidApi.scanEntries(id, files);
    },
    onSuccess: (stats) => {
      setMessage(`Scan done: ${stats.added} added, ${stats.updated} updated, ${stats.missing} missing.`);
      qc.invalidateQueries();
    },
    onError: (e) => setMessage(String(e)),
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
      setMessage("Rescan done.");
      qc.invalidateQueries();
    },
    onError: (e) => setMessage(String(e)),
  });

  const save = useMutation({
    mutationFn: () =>
      api.setSettings({
        tmdb_token: token ?? settings.data?.tmdb_token ?? "",
        proxy_url: proxy ?? settings.data?.proxy_url ?? "",
        tmdb_language: language ?? settings.data?.tmdb_language ?? "en-US",
        player_linux_path:
          playerPath ?? settings.data?.player_linux_path ?? "",
      }),
    onSuccess: () => setMessage("Settings saved."),
    onError: (e) => setMessage(String(e)),
  });

  return (
    <div className="max-w-xl space-y-8 p-6">
      <h1 className="text-xl font-semibold">Settings</h1>

      <section>
        <h2 className="mb-2 font-medium">Library folders</h2>
        {libraries.data?.map((l) => (
          <div
            key={l.id}
            className="mb-2 flex items-center justify-between rounded-panel bg-surface px-3 py-2"
          >
            <span className="truncate text-sm">{l.location}</span>
            <button
              className="ml-3 shrink-0 rounded-panel bg-surface-2 px-3 py-1 text-sm"
              onClick={() => rescan.mutate(l)}
            >
              Rescan
            </button>
            <button
              className="ml-2 shrink-0 rounded-panel bg-surface-2 px-3 py-1 text-sm text-danger"
              onClick={() => {
                if (window.confirm("Remove this library and its titles?")) {
                  api
                    .removeLibrary(l.id)
                    .then(() => qc.invalidateQueries())
                    .catch((e) => setMessage(String(e)));
                }
              }}
            >
              Remove
            </button>
          </div>
        ))}
        {isAndroid ? (
          <button
            className="rounded-panel bg-accent px-4 py-2 text-sm text-white disabled:opacity-50"
            disabled={chooseFolder.isPending}
            onClick={() => chooseFolder.mutate()}
          >
            Choose folder
          </button>
        ) : (
        <div className="flex gap-2">
          <input
            value={folder}
            onChange={(e) => setFolder(e.target.value)}
            placeholder="/home/you/Movies"
            className="min-w-0 flex-1 rounded-panel bg-surface px-3 py-2 text-sm outline-none"
          />
          <button
            className="rounded-panel bg-accent px-4 py-2 text-sm text-white disabled:opacity-50"
            disabled={!folder.trim() || addAndScan.isPending}
            onClick={() => addAndScan.mutate()}
          >
            Add &amp; scan
          </button>
        </div>
        )}
      </section>

      <section>
        <h2 className="mb-2 font-medium">TMDB</h2>
        <label className="mb-1 block text-sm text-muted">
          API Read Access Token
        </label>
        <input
          type="password"
          value={token ?? settings.data?.tmdb_token ?? ""}
          onChange={(e) => setToken(e.target.value)}
          className="mb-3 w-full rounded-panel bg-surface px-3 py-2 text-sm outline-none"
        />
        <label className="mb-1 block text-sm text-muted">
          Proxy URL (optional, e.g. socks5h://127.0.0.1:1080)
        </label>
        <input
          value={proxy ?? settings.data?.proxy_url ?? ""}
          onChange={(e) => setProxy(e.target.value)}
          className="mb-3 w-full rounded-panel bg-surface px-3 py-2 text-sm outline-none"
        />
        <button
          className="rounded-panel bg-accent px-4 py-2 text-sm text-white"
          onClick={() => save.mutate()}
        >
          Save
        </button>
        <button
          className="ml-2 rounded-panel bg-surface px-4 py-2 text-sm"
          onClick={() =>
            api
              .testTmdb()
              .then(setMessage)
              .catch((e) => setMessage(String(e)))
          }
        >
          Test connection
        </button>
        <button
          className="ml-2 rounded-panel bg-surface px-4 py-2 text-sm"
          onClick={() =>
            api
              .fetchMetadata()
              .then(() => setMessage("Fetching posters in background…"))
              .catch((e) => setMessage(String(e)))
          }
        >
          Fetch posters
        </button>
        <label className="mb-1 mt-4 block text-sm text-muted">
          TMDB language (e.g. en-US, fa-IR)
        </label>
        <input
          value={language ?? settings.data?.tmdb_language ?? "en-US"}
          onChange={(e) => setLanguage(e.target.value)}
          className="w-full rounded-panel bg-surface px-3 py-2 text-sm outline-none"
        />
        {!isAndroid && (
          <>
            <label className="mb-1 mt-4 block text-sm text-muted">
              Linux player path (default: mpv)
            </label>
            <input
              value={playerPath ?? settings.data?.player_linux_path ?? ""}
              onChange={(e) => setPlayerPath(e.target.value)}
              placeholder="mpv"
              className="w-full rounded-panel bg-surface px-3 py-2 text-sm outline-none"
            />
          </>
        )}
      </section>

      {message && <p className="text-sm text-muted">{message}</p>}

      <section className="mt-8">
        <h2 className="mb-2 font-medium">Android player</h2>
        <select
          className="rounded-panel bg-surface px-3 py-2 text-sm"
          value={settings.data?.player_android_package ?? ""}
          onChange={(e) =>
            api
              .setSettings({ player_android_package: e.target.value })
              .then(() => qc.invalidateQueries())
          }
        >
          <option value="">System chooser</option>
          <option value="is.xyz.mpv">mpv-android</option>
          <option value="com.mxtech.videoplayer.ad">MX Player</option>
          <option value="com.mxtech.videoplayer.pro">MX Player Pro</option>
          <option value="org.videolan.vlc">VLC</option>
        </select>
      </section>
      <section className="mt-8">
        <h2 className="mb-2 font-medium">Library stats</h2>
        {stats.data && (
          <p className="text-sm text-muted">
            {stats.data.movies} movies · {stats.data.series} series ·{" "}
            {stats.data.episodes} episodes · {stats.data.watched} watched ·
            image cache {(stats.data.cache_bytes / 1048576).toFixed(1)} MB
          </p>
        )}
        <button
          className="mt-2 rounded-panel bg-surface px-3 py-1 text-sm"
          onClick={() => api.clearCache().then(() => qc.invalidateQueries())}
        >
          Clear image cache
        </button>
      </section>

      <section className="mt-8">
        <h2 className="mb-2 font-medium">About</h2>
        <p className="text-sm text-muted">
          This product uses the TMDB API but is not endorsed or certified by
          TMDB.
        </p>
      </section>
    </div>
  );
}
