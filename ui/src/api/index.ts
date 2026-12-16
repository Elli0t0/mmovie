import { invoke } from "@tauri-apps/api/core";

export interface Library {
  id: number;
  location: string;
  label: string | null;
  added_at: number;
}

export interface Title {
  id: number;
  kind: "movie" | "series";
  title: string;
  original_title: string | null;
  year: number | null;
  release_date: string | null;
  tmdb_id: number | null;
  overview: string | null;
  tagline: string | null;
  runtime_min: number | null;
  genres: string | null;
  cast_json: string | null;
  tmdb_rating: number | null;
  poster_path: string | null;
  backdrop_path: string | null;
  match_status: string;
  added_at: number;
  franchise_id: number | null;
  franchise_name: string | null;
  ambient_rgb: string | null;
  imdb_id: string | null;
  imdb_rating: number | null;
}

/** Slim list DTO (Phase 1.2): list/home rows only; full Title via getDetails. */
export interface TitleCard {
  id: number;
  kind: "movie" | "series";
  title: string;
  year: number | null;
  runtime_min: number | null;
  tmdb_rating: number | null;
  imdb_rating: number | null;
  poster_path: string | null;
  backdrop_path: string | null;
  match_status: string;
  added_at: number;
  tagline: string | null;
}

export interface HomeFeed {
  recent_movies: TitleCard[];
  recent_series: TitleCard[];
  favorites: TitleCard[];
  mosaic: TitleCard[];
  hero: TitleCard[];
  film_of_day: TitleCard | null;
  on_this_day: TitleCard[];
}

export interface Franchise {
  franchise_id: number;
  name: string;
  title_ids: number[];
  next_title_id: number | null;
}

export interface WatchLogEntry {
  id: number; title_id: number; title: string; kind: string;
  poster_path: string | null; year: number | null; rating: number | null;
  season: number | null; episode: number | null; watched_at: number;
}

export interface ImportedEntry {
  id: number; name: string; year: number | null; uri: string | null;
  title_id: number | null; poster_path: string | null;
}
export interface ImportSummary { imported: number; owned: number; not_in_library: number; }

export interface RecapStats {
  total: number; movies: number; episodes: number; minutes: number;
  distinct_titles: number; avg_rating: number | null; rated: number;
  favorites: number; genres: { genre: string; count: number }[];
  histogram: number[]; days: { day: string; count: number }[];
}

export interface IndexStats {
  added: number;
  updated: number;
  unchanged: number;
  missing: number;
}

const apiBase = {
  listLibraries: () => invoke<Library[]>("list_libraries"),
  addLibrary: (location: string) =>
    invoke<number>("add_library", { location, label: null }),
  scanLibrary: (libraryId: number) =>
    invoke<IndexStats>("scan_library", { libraryId }),
  listTitles: (args: {
    kind?: string;
    query?: string;
    sort?: string;
    limit?: number;
    offset?: number;
    genre?: string;
    yearFrom?: number;
    yearTo?: number;
    watched?: boolean;
    minPersonal?: number;
    unmatched?: boolean;
    favorite?: boolean;
    runtimeMin?: number;
    runtimeMax?: number;
    includeHidden?: boolean;
  }) =>
    invoke<TitleCard[]>("list_titles", {
      kind: args.kind ?? null,
      query: args.query ?? null,
      sort: args.sort ?? null,
      limit: args.limit ?? null,
      offset: args.offset ?? null,
      genre: args.genre ?? null,
      yearFrom: args.yearFrom ?? null,
      yearTo: args.yearTo ?? null,
      watched: args.watched ?? null,
      minPersonal: args.minPersonal ?? null,
      unmatched: args.unmatched ?? null,
      favorite: args.favorite ?? null,
      runtimeMin: args.runtimeMin ?? null,
      runtimeMax: args.runtimeMax ?? null,
      includeHidden: args.includeHidden ?? null,
    }),
  listGenres: () => invoke<string[]>("list_genres"),
  listFranchises: () => invoke<Franchise[]>("list_franchises"),
  listWatchLog: () => invoke<WatchLogEntry[]>("list_watch_log"),
  recapStats: () => invoke<RecapStats>("recap_stats"),
  setWatchlist: (titleId: number, on: boolean) =>
    invoke<void>("set_watchlist", { titleId, on }),
  listWatchlist: () => invoke<TitleCard[]>("list_watchlist"),
  setTitleHidden: (titleId: number, hidden: boolean) =>
    invoke<void>("set_title_hidden", { titleId, hidden }),
  listHiddenTitles: () => invoke<TitleCard[]>("list_hidden_titles"),
  homeFeed: () => invoke<HomeFeed>("home_feed"),
  importLetterboxd: (csv: string) =>
    invoke<ImportSummary>("import_letterboxd", { csv }),
  listImported: () => invoke<ImportedEntry[]>("list_imported"),
  deleteImported: (id: number) => invoke<void>("delete_imported", { id }),
  getSettings: () => invoke<Record<string, string>>("get_settings"),
  setSettings: (values: Record<string, string>) =>
    invoke<void>("set_settings", { values }),
  cacheStills: (titleId: number, season: number) =>
    invoke<void>("cache_stills", { titleId, season }),
};


export interface EpisodeRow {
  id: number; season: number; episode: number;
  name: string | null; overview: string | null; still_path: string | null;
  runtime_min: number | null; air_date: string | null; file_id: number | null;
  progress_seconds: number; duration_seconds: number; is_watched: boolean;
}

export interface TitleDetails {
  title: Title;
  episodes: EpisodeRow[];
  file_id: number | null;
  progress_seconds: number;
  duration_seconds: number;
  is_watched: boolean;
  rating: number | null;
  notes: string | null;
  favorite: boolean;
  watchlist: boolean;
  collection_ids: number[];
}

export interface Collection {
  id: number; name: string; title_ids: number[];
}

export interface TmdbHit { id: number; title: string | null; year: number | null; overview: string | null; }

const api2 = {
  getDetails: (titleId: number) =>
    invoke<TitleDetails | null>("get_details", { titleId }),
  setUserData: (titleId: number, rating: number | null, notes: string | null, favorite: boolean) =>
    invoke<void>("set_user_data", { titleId, rating, notes, favorite }),
  setFileWatched: (fileId: number, watched: boolean) =>
    invoke<void>("set_file_watched", { fileId, watched }),
  listCollections: () => invoke<Collection[]>("list_collections"),
  createCollection: (name: string) => invoke<number>("create_collection", { name }),
  deleteCollection: (id: number) => invoke<void>("delete_collection", { id }),
  setCollectionItem: (collectionId: number, titleId: number, present: boolean) =>
    invoke<void>("set_collection_item", { collectionId, titleId, present }),
  searchTmdb: (kind: string, query: string) =>
    invoke<TmdbHit[]>("search_tmdb", { kind, query }),
  fixMatch: (titleId: number, tmdbId: number) =>
    invoke<void>("fix_match", { titleId, tmdbId }),
  retryMatch: (titleId: number) => invoke<void>("retry_match", { titleId }),
  setFilesWatched: (fileIds: number[], watched: boolean) =>
    invoke<void>("set_files_watched", { fileIds, watched }),
};

export interface ContinueItem {
  file_id: number; title_id: number; title: string;
  poster_path: string | null; backdrop_path: string | null;
  season: number | null; episode: number | null;
  progress_seconds: number; duration_seconds: number; last_played_at: number;
}

const api3 = {
  continueWatching: () => invoke<ContinueItem[]>("continue_watching"),
  playFile: (fileId: number) => invoke<void>("play_file", { fileId }),
};

export interface Stats {
  movies: number; series: number; episodes: number; watched: number; cache_bytes: number;
}

export interface LibraryHealth {
  total: number; matched: number; year_null: number; release_date_null: number;
  poster_null: number; imdb_null: number; hidden: number; not_found: number;
  last_repair_repaired: number | null; last_repair_failed: number | null;
  last_repair_at: number | null;
}
const api4 = {
  getStats: () => invoke<Stats>("get_stats"),
  clearCache: () => invoke<void>("clear_cache"),
};

export const isAndroid = /android/i.test(navigator.userAgent);

export interface RawFileEntry {
  location: string; relative_path: string; size: number; modified: number;
}

export const androidApi = {
  pickFolder: () =>
    invoke<{ uri: string }>("plugin:mmovie-android|pickFolder"),
  listVideos: (uri: string) =>
    invoke<{ files: RawFileEntry[] }>("plugin:mmovie-android|listVideos", { uri }),
  scanEntries: (libraryId: number, entries: RawFileEntry[]) =>
    invoke<IndexStats>("scan_library_entries", { libraryId, entries }),
};

export const androidPlay = {
  play: (uri: string, packageName: string, resumeMs: number) =>
    invoke<{ resultCode: number }>("plugin:mmovie-android|play", {
      uri, packageName, resumeMs,
    }),
  fileLocation: (fileId: number) =>
    invoke<string>("get_file_location", { fileId }),
};

const settingsApi = {
  testTmdb: () => invoke<string>("test_tmdb"),
  fetchMetadata: () => invoke<void>("fetch_metadata"),
  libraryHealth: () => invoke<LibraryHealth>("library_health"),
  refreshMetadata: () => invoke<void>("refresh_metadata"),
  removeLibrary: (libraryId: number) =>
    invoke<void>("remove_library", { libraryId }),
};

const collectionsApi = {
  renameCollection: (id: number, name: string) =>
    invoke<void>("rename_collection", { id, name }),
  reorderCollection: (id: number, titleIds: number[]) =>
    invoke<void>("reorder_collection", { id, titleIds }),
};

/** Single typed API surface (hand-written; ts-rs/specta not adopted: few types, no build step). */
export const api = { ...apiBase, ...api2, ...api3, ...api4, ...settingsApi, ...collectionsApi };
