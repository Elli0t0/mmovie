import { invoke, convertFileSrc } from "@tauri-apps/api/core";
import { appDataDir, join } from "@tauri-apps/api/path";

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
}

export interface IndexStats {
  added: number;
  updated: number;
  unchanged: number;
  missing: number;
}

export const api = {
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
  }) =>
    invoke<Title[]>("list_titles", {
      kind: args.kind ?? null,
      query: args.query ?? null,
      sort: args.sort ?? null,
      limit: args.limit ?? null,
      offset: args.offset ?? null,
    }),
  getSettings: () => invoke<Record<string, string>>("get_settings"),
  setSettings: (values: Record<string, string>) =>
    invoke<void>("set_settings", { values }),
};

let dataDirPromise: Promise<string> | null = null;

/** Local cached image path (relative to <app_data>/images) -> asset URL. */
export async function imageUrl(rel: string | null): Promise<string | null> {
  if (!rel) return null;
  dataDirPromise ??= appDataDir();
  const dir = await dataDirPromise;
  return convertFileSrc(await join(dir, "images", rel));
}
