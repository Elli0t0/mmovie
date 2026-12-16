use crate::state::AppState;
use mmovie_core::db::models::{HomeFeed, Library, TitleCard};
use mmovie_core::db::queries;
use mmovie_core::images::ImageCache;
use mmovie_core::indexer::{index_files, IndexStats};
use mmovie_core::metadata::{
    backfill_ambient_local, backfill_backdrop_thumbs, backfill_imdb,
    cache_stills as cache_stills_core, enrich_pending, metadata_repair_candidates,
    repair_missing_posters, repair_years_network, EnrichSummary,
};
use mmovie_core::scanner::{FileSource, FsSource};
use mmovie_core::{settings, tmdb::Tmdb};
use std::collections::HashMap;
use tauri::{AppHandle, Emitter, State};

fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

#[derive(Clone, serde::Serialize)]
pub struct ProgressPayload {
    pub done: usize,
    pub total: usize,
}

#[tauri::command]
pub fn list_libraries(state: State<'_, AppState>) -> Result<Vec<Library>, String> {
    queries::list_libraries(&state.lock_db()).map_err(err)
}

#[tauri::command]
pub fn add_library(
    state: State<'_, AppState>,
    location: String,
    label: Option<String>,
) -> Result<i64, String> {
    queries::add_library(&state.lock_db(), &location, label.as_deref()).map_err(err)
}

#[tauri::command]
pub async fn scan_library(
    app: AppHandle,
    state: State<'_, AppState>,
    library_id: i64,
) -> Result<IndexStats, String> {
    let location = {
        let conn = state.lock_db();
        queries::get_library(&conn, library_id)
            .map_err(err)?
            .ok_or("library not found")?
            .location
    };
    let _ = app.emit("scan-progress", ProgressPayload { done: 0, total: 0 });
    let files = FsSource {
        root: location.into(),
    }
    .list()
    .map_err(err)?;
    let stats = {
        let mut conn = state.lock_db();
        index_files(&mut conn, library_id, &files).map_err(err)?
    };
    let _ = app.emit(
        "scan-progress",
        ProgressPayload {
            done: files.len(),
            total: files.len(),
        },
    );

    spawn_enrich(app, &state, EnrichMode::Pending);
    Ok(stats)
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub fn list_titles(
    state: State<'_, AppState>,
    kind: Option<String>,
    query: Option<String>,
    sort: Option<String>,
    limit: Option<i64>,
    offset: Option<i64>,
    genre: Option<String>,
    year_from: Option<i64>,
    year_to: Option<i64>,
    watched: Option<bool>,
    min_personal: Option<f64>,
    unmatched: Option<bool>,
    favorite: Option<bool>,
    runtime_min: Option<i64>,
    runtime_max: Option<i64>,
    include_hidden: Option<bool>,
) -> Result<Vec<TitleCard>, String> {
    let params = queries::ListTitlesParams {
        kind,
        query,
        sort,
        limit,
        offset,
        genre,
        year_from,
        year_to,
        watched,
        min_personal,
        unmatched,
        favorite,
        runtime_min,
        runtime_max,
        include_hidden: include_hidden.unwrap_or(false),
    };
    queries::list_titles(&state.lock_db(), &params).map_err(err)
}

#[tauri::command]
pub fn set_title_hidden(
    state: State<'_, AppState>,
    title_id: i64,
    hidden: bool,
) -> Result<(), String> {
    queries::set_title_hidden(&state.lock_db(), title_id, hidden).map_err(err)
}

#[tauri::command]
pub fn list_hidden_titles(state: State<'_, AppState>) -> Result<Vec<TitleCard>, String> {
    queries::list_hidden_titles(&state.lock_db()).map_err(err)
}

#[tauri::command]
pub fn home_feed(state: State<'_, AppState>) -> Result<HomeFeed, String> {
    queries::home_feed(&state.lock_db()).map_err(err)
}

#[tauri::command]
pub fn list_genres(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    queries::list_genres(&state.lock_db()).map_err(err)
}

#[tauri::command]
pub fn list_franchises(
    state: State<'_, AppState>,
) -> Result<Vec<mmovie_core::db::models::Franchise>, String> {
    queries::list_franchises(&state.lock_db()).map_err(err)
}

#[tauri::command]
pub fn list_watch_log(state: State<'_, AppState>) -> Result<Vec<queries::WatchLogEntry>, String> {
    queries::list_watch_log(&state.lock_db(), 1000).map_err(err)
}

#[tauri::command]
pub fn recap_stats(state: State<'_, AppState>) -> Result<queries::RecapStats, String> {
    queries::recap_stats(&state.lock_db()).map_err(err)
}

#[tauri::command]
pub fn set_watchlist(state: State<'_, AppState>, title_id: i64, on: bool) -> Result<(), String> {
    queries::set_watchlist(&state.lock_db(), title_id, on).map_err(err)
}

#[tauri::command]
pub fn list_watchlist(state: State<'_, AppState>) -> Result<Vec<TitleCard>, String> {
    queries::list_watchlist(&state.lock_db()).map_err(err)
}

#[tauri::command]
pub fn import_letterboxd(
    state: State<'_, AppState>,
    csv: String,
) -> Result<queries::ImportSummary, String> {
    let mut conn = state.lock_db();
    queries::import_letterboxd(&mut conn, &csv).map_err(err)
}

#[tauri::command]
pub fn list_imported(state: State<'_, AppState>) -> Result<Vec<queries::ImportedEntry>, String> {
    queries::list_imported(&state.lock_db()).map_err(err)
}

#[tauri::command]
pub fn delete_imported(state: State<'_, AppState>, id: i64) -> Result<(), String> {
    queries::delete_imported(&state.lock_db(), id).map_err(err)
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<HashMap<String, String>, String> {
    let conn = state.lock_db();
    let mut stmt = conn
        .prepare("SELECT key, value FROM settings")
        .map_err(err)?;
    let rows = stmt
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
        .map_err(err)?;
    let mut out = HashMap::new();
    for row in rows {
        let (k, v) = row.map_err(err)?;
        out.insert(k, v);
    }
    Ok(out)
}

#[tauri::command]
pub fn set_settings(
    state: State<'_, AppState>,
    values: HashMap<String, String>,
) -> Result<(), String> {
    let conn = state.lock_db();
    for (k, v) in &values {
        settings::set(&conn, k, v).map_err(err)?;
    }
    Ok(())
}

#[tauri::command]
pub fn get_details(
    state: State<'_, AppState>,
    title_id: i64,
) -> Result<Option<queries::TitleDetails>, String> {
    queries::get_title_details(&state.lock_db(), title_id).map_err(err)
}

#[tauri::command]
pub fn set_user_data(
    state: State<'_, AppState>,
    title_id: i64,
    rating: Option<f64>,
    notes: Option<String>,
    favorite: bool,
) -> Result<(), String> {
    queries::set_user_data(
        &state.lock_db(),
        title_id,
        rating,
        notes.as_deref(),
        favorite,
    )
    .map_err(err)
}

#[tauri::command]
pub fn set_file_watched(
    state: State<'_, AppState>,
    file_id: i64,
    watched: bool,
) -> Result<(), String> {
    queries::set_file_watched(&state.lock_db(), file_id, watched).map_err(err)
}

#[tauri::command]
pub fn list_collections(state: State<'_, AppState>) -> Result<Vec<queries::Collection>, String> {
    queries::list_collections(&state.lock_db()).map_err(err)
}

#[tauri::command]
pub fn create_collection(state: State<'_, AppState>, name: String) -> Result<i64, String> {
    queries::create_collection(&state.lock_db(), &name).map_err(err)
}

#[tauri::command]
pub fn delete_collection(state: State<'_, AppState>, id: i64) -> Result<(), String> {
    queries::delete_collection(&state.lock_db(), id).map_err(err)
}

#[tauri::command]
pub fn set_collection_item(
    state: State<'_, AppState>,
    collection_id: i64,
    title_id: i64,
    present: bool,
) -> Result<(), String> {
    queries::set_collection_item(&state.lock_db(), collection_id, title_id, present).map_err(err)
}

fn tmdb_from_settings(state: &AppState) -> Result<Tmdb, String> {
    let conn = state.lock_db();
    let token = settings::get(&conn, "tmdb_token")
        .map_err(err)?
        .filter(|t| !t.is_empty())
        .ok_or("TMDB token not set")?;
    let lang = settings::get(&conn, "tmdb_language")
        .map_err(err)?
        .unwrap_or_else(|| "en-US".into());
    let proxy = settings::get(&conn, "proxy_url").map_err(err)?;
    Tmdb::new(&token, &lang, proxy.as_deref()).map_err(err)
}

#[derive(serde::Serialize)]
pub struct TmdbHit {
    pub id: i64,
    pub title: Option<String>,
    pub year: Option<u16>,
    pub overview: Option<String>,
}

#[tauri::command]
pub async fn search_tmdb(
    state: State<'_, AppState>,
    kind: String,
    query: String,
) -> Result<Vec<TmdbHit>, String> {
    let tmdb = tmdb_from_settings(&state)?;
    let hits = if kind == "series" {
        tmdb.search_tv(&query, None).await
    } else {
        tmdb.search_movie(&query, None).await
    }
    .map_err(err)?;
    Ok(hits
        .into_iter()
        .map(|h| TmdbHit {
            year: h.year(),
            id: h.id,
            title: h.title,
            overview: h.overview,
        })
        .collect())
}

#[tauri::command]
pub async fn fix_match(
    app: AppHandle,
    state: State<'_, AppState>,
    title_id: i64,
    tmdb_id: i64,
) -> Result<(), String> {
    let tmdb = tmdb_from_settings(&state)?;
    let images = ImageCache::new(state.images_dir.clone());
    mmovie_core::metadata::apply_manual_match(&state.db, &tmdb, &images, title_id, tmdb_id)
        .await
        .map_err(err)?;
    // Pick up the IMDb rating (and ambient color) for the new match.
    spawn_enrich(app, &state, EnrichMode::Pending);
    Ok(())
}

#[tauri::command]
pub fn continue_watching(state: State<'_, AppState>) -> Result<Vec<queries::ContinueItem>, String> {
    queries::continue_watching(&state.lock_db()).map_err(err)
}

#[cfg(all(unix, not(target_os = "android")))]
#[tauri::command]
pub async fn play_file(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    file_id: i64,
) -> Result<(), String> {
    use mmovie_core::player::{apply_progress, mpv_ipc, play_info};
    let (location, resume, player) = {
        let conn = state.lock_db();
        play_info(&conn, file_id).map_err(err)?
    };
    let db = state.db.clone();
    tauri::async_runtime::spawn(async move {
        let req = mpv_ipc::PlayRequest {
            mpv_bin: player,
            location,
            start_secs: resume,
        };
        let app2 = app.clone();
        let result = mpv_ipc::play(req, |p| {
            let _ = app2.emit("playback-progress", (file_id, p.position, p.duration));
            if let Ok(conn) = db.lock() {
                let _ = apply_progress(&conn, file_id, p);
            }
        })
        .await;
        if let Err(e) = result {
            let _ = app.emit("playback-error", e.to_string());
        }
        let _ = app.emit("playback-ended", file_id);
    });
    Ok(())
}

#[cfg(any(not(unix), target_os = "android"))]
#[tauri::command]
pub async fn play_file(file_id: i64) -> Result<(), String> {
    let _ = file_id;
    Err("Android playback not implemented yet (Step 2)".into())
}

#[derive(serde::Serialize)]
pub struct Stats {
    pub movies: i64,
    pub series: i64,
    pub episodes: i64,
    pub watched: i64,
    pub cache_bytes: u64,
}

#[tauri::command]
pub fn get_stats(state: State<'_, AppState>) -> Result<Stats, String> {
    let conn = state.lock_db();
    let count =
        |sql: &str| -> Result<i64, String> { conn.query_row(sql, [], |r| r.get(0)).map_err(err) };
    Ok(Stats {
        movies: count("SELECT COUNT(*) FROM titles WHERE kind='movie'")?,
        series: count("SELECT COUNT(*) FROM titles WHERE kind='series'")?,
        episodes: count("SELECT COUNT(*) FROM episodes")?,
        watched: count("SELECT COUNT(*) FROM watch_state WHERE is_watched=1")?,
        cache_bytes: ImageCache::new(state.images_dir.clone()).size_bytes(),
    })
}

#[tauri::command]
pub fn clear_cache(state: State<'_, AppState>) -> Result<(), String> {
    ImageCache::new(state.images_dir.clone())
        .clear()
        .map_err(err)
}

/// Android scan: entries come from the Kotlin plugin's listVideos (SAF).
#[tauri::command]
pub async fn scan_library_entries(
    app: AppHandle,
    state: State<'_, AppState>,
    library_id: i64,
    entries: Vec<mmovie_core::scanner::RawFile>,
) -> Result<IndexStats, String> {
    use mmovie_core::scanner::{AndroidSource, FileSource};
    let files = AndroidSource { entries }.list().map_err(err)?;
    let stats = {
        let mut conn = state.lock_db();
        index_files(&mut conn, library_id, &files).map_err(err)?
    };
    let _ = app.emit(
        "scan-progress",
        ProgressPayload {
            done: files.len(),
            total: files.len(),
        },
    );
    spawn_enrich(app, &state, EnrichMode::Pending);
    Ok(stats)
}

#[tauri::command]
pub fn get_file_location(state: State<'_, AppState>, file_id: i64) -> Result<String, String> {
    let conn = state.lock_db();
    conn.query_row("SELECT location FROM files WHERE id = ?1", [file_id], |r| {
        r.get(0)
    })
    .map_err(err)
}

#[tauri::command]
pub async fn test_tmdb(state: State<'_, AppState>) -> Result<String, String> {
    let tmdb = tmdb_from_settings(&state)?;
    let hits = tmdb.search_movie("test", None).await.map_err(err)?;
    Ok(format!("TMDB OK ({} results)", hits.len()))
}

#[tauri::command]
pub fn remove_library(state: State<'_, AppState>, library_id: i64) -> Result<(), String> {
    let mut conn = state.lock_db();
    queries::remove_library(&mut conn, library_id).map_err(err)
}

#[tauri::command]
pub fn rename_collection(state: State<'_, AppState>, id: i64, name: String) -> Result<(), String> {
    queries::rename_collection(&state.lock_db(), id, &name).map_err(err)
}

#[tauri::command]
pub fn reorder_collection(
    state: State<'_, AppState>,
    id: i64,
    title_ids: Vec<i64>,
) -> Result<(), String> {
    queries::reorder_collection(&state.lock_db(), id, &title_ids).map_err(err)
}

#[derive(Clone, Copy, PartialEq)]
enum EnrichMode {
    /// Pending titles only (scan / retry one).
    Pending,
    /// Pending + one repair round (Fetch posters).
    Fetch,
    /// Repair rounds until no candidates remain (Diagnostics, A6).
    Refresh,
    /// Cheap year pass + one heavy round at startup (A6).
    Startup,
}

pub fn spawn_startup_repair(app: AppHandle, state: &AppState) {
    spawn_enrich(app, state, EnrichMode::Startup);
}

fn spawn_enrich(app: AppHandle, state: &AppState, mode: EnrichMode) {
    let (token, lang, proxy, omdb_key) = {
        let conn = state.lock_db();
        (
            settings::get(&conn, "tmdb_token").ok().flatten(),
            settings::get(&conn, "tmdb_language")
                .ok()
                .flatten()
                .unwrap_or_else(|| "en-US".into()),
            settings::get(&conn, "proxy_url").ok().flatten(),
            settings::get(&conn, "omdb_api_key").ok().flatten(),
        )
    };
    let db = state.db.clone();
    let images_dir = state.images_dir.clone();
    tauri::async_runtime::spawn(async move {
        let images = ImageCache::new(images_dir);
        // Cheap local pass first, always: fill ambient colors from
        // cached posters (all titles, no network) even with no token.
        if let Err(e) = backfill_ambient_local(&db, &images) {
            eprintln!("mmovie: ambient backfill failed: {e}");
        }
        {
            let conn = db.lock().unwrap_or_else(|e| e.into_inner());
            match queries::repair_missing_years(&conn) {
                Ok((filled, _)) if filled > 0 => {
                    eprintln!("mmovie: years filled from release_date for {filled} titles")
                }
                Ok(_) => {}
                Err(e) => eprintln!("mmovie: year repair failed: {e}"),
            }
        }
        let mut summary = EnrichSummary::default();
        if let Some(token) = token.filter(|t| !t.is_empty()) {
            match Tmdb::new(&token, &lang, proxy.as_deref()) {
                Ok(tmdb) => {
                    // One-shot apostrophe-fix rematch (flag in settings).
                    {
                        let conn = db.lock().unwrap_or_else(|e| e.into_inner());
                        match queries::rematch_v2_once(&conn) {
                            Ok(n) if n > 0 => {
                                eprintln!("mmovie: rematch_v2 retrying {n} titles")
                            }
                            Ok(_) => {}
                            Err(e) => eprintln!("mmovie: rematch_v2 failed: {e}"),
                        }
                    }
                    if mode != EnrichMode::Startup {
                        let app2 = app.clone();
                        match enrich_pending(&db, &tmdb, &images, move |done, total| {
                            let _ = app2.emit("metadata-progress", ProgressPayload { done, total });
                        })
                        .await
                        {
                            Ok(s) => summary.merge(s),
                            Err(e) => {
                                let _ = app.emit("playback-error", format!("Metadata: {e}"));
                            }
                        }
                    }
                    if mode != EnrichMode::Pending {
                        // Cheap uncapped year pass first, then the capped
                        // heavy poster/cast pass; Refresh loops until no
                        // candidates remain or a round makes no progress.
                        let tmdb = std::sync::Arc::new(tmdb);
                        let initial = {
                            let conn = db.lock().unwrap_or_else(|e| e.into_inner());
                            metadata_repair_candidates(&conn).unwrap_or(0)
                        };
                        let mut done = 0usize;
                        loop {
                            let before = {
                                let conn = db.lock().unwrap_or_else(|e| e.into_inner());
                                metadata_repair_candidates(&conn).unwrap_or(0)
                            };
                            if before == 0 {
                                break;
                            }
                            match repair_years_network(&db, tmdb.clone()).await {
                                Ok((repaired, failed)) => {
                                    summary.matched += repaired;
                                    summary.failed += failed;
                                }
                                Err(e) => {
                                    let _ = app.emit("playback-error", format!("Metadata: {e}"));
                                    break;
                                }
                            }
                            match repair_missing_posters(&db, &tmdb, &images).await {
                                Ok(repair) => summary.merge(repair),
                                Err(e) => {
                                    let _ = app.emit("playback-error", format!("Metadata: {e}"));
                                    break;
                                }
                            }
                            let after = {
                                let conn = db.lock().unwrap_or_else(|e| e.into_inner());
                                metadata_repair_candidates(&conn).unwrap_or(0)
                            };
                            done += before.saturating_sub(after);
                            let _ = app.emit(
                                "metadata-progress",
                                ProgressPayload {
                                    done,
                                    total: initial,
                                },
                            );
                            if mode != EnrichMode::Refresh || after == 0 || after >= before {
                                break;
                            }
                        }
                        // Cumulative summary for Diagnostics (the year
                        // pass records its own round; this is the total).
                        if initial > 0 {
                            let conn = db.lock().unwrap_or_else(|e| e.into_inner());
                            if let Err(e) =
                                queries::record_repair(&conn, summary.matched, summary.failed)
                            {
                                eprintln!("mmovie: record repair failed: {e}");
                            }
                        }
                    }
                }
                Err(e) => {
                    let _ = app.emit("playback-error", format!("Metadata: {e}"));
                }
            }
        }
        // IMDb ratings via OMDb: cached once per title, capped per run.
        if let Some(key) = omdb_key.filter(|k| !k.is_empty()) {
            match backfill_imdb(&db, &key, proxy.as_deref()).await {
                Ok(filled) => summary.matched += filled,
                Err(e) => eprintln!("mmovie: IMDb backfill failed: {e}"),
            }
        }
        let _ = app.emit("metadata-done", summary);
        // Low-priority w780 backdrop thumbs for existing titles,
        // sequential + cancellable; refresh UI if any landed.
        match mmovie_core::tmdb::http_client(proxy.as_deref()) {
            Ok(http) => {
                let cancel = std::sync::atomic::AtomicBool::new(false);
                match backfill_backdrop_thumbs(&db, &http, &images, &cancel).await {
                    Ok(n) if n > 0 => {
                        eprintln!("mmovie: backdrop thumbs filled for {n} titles");
                        let _ = app.emit("metadata-done", EnrichSummary::default());
                    }
                    Ok(_) => {}
                    Err(e) => eprintln!("mmovie: backdrop thumb backfill failed: {e}"),
                }
            }
            Err(e) => eprintln!("mmovie: backdrop thumb backfill client failed: {e}"),
        }
    });
}

#[tauri::command]
pub fn fetch_metadata(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    {
        let conn = state.lock_db();
        conn.execute(
            "UPDATE titles SET match_status = 'pending' WHERE match_status = 'not_found'",
            [],
        )
        .map_err(err)?;
    }
    spawn_enrich(app, &state, EnrichMode::Fetch);
    Ok(())
}

#[tauri::command]
pub fn library_health(state: State<'_, AppState>) -> Result<queries::LibraryHealth, String> {
    queries::library_health(&state.lock_db()).map_err(err)
}

/// Diagnostics "Refresh metadata now" (A6): repair rounds in the
/// background until no candidates remain; progress via
/// metadata-progress / metadata-done events.
#[tauri::command]
pub fn refresh_metadata(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    spawn_enrich(app, &state, EnrichMode::Refresh);
    Ok(())
}

#[tauri::command]
pub fn retry_match(
    app: AppHandle,
    state: State<'_, AppState>,
    title_id: i64,
) -> Result<(), String> {
    {
        let conn = state.lock_db();
        conn.execute(
            "UPDATE titles SET match_status = 'pending' WHERE id = ?1",
            [title_id],
        )
        .map_err(err)?;
    }
    spawn_enrich(app, &state, EnrichMode::Pending);
    Ok(())
}

#[tauri::command]
pub fn set_files_watched(
    state: State<'_, AppState>,
    file_ids: Vec<i64>,
    watched: bool,
) -> Result<(), String> {
    let mut conn = state.lock_db();
    queries::set_files_watched(&mut conn, &file_ids, watched).map_err(err)
}

/// Phase E: download one season's episode stills (w300). Silent on
/// failure — offline just leaves number tiles. No-op when the
/// episode_stills setting is off.
#[tauri::command]
pub async fn cache_stills(
    state: State<'_, AppState>,
    title_id: i64,
    season: i64,
) -> Result<(), String> {
    let (paths, proxy) = {
        let conn = state.lock_db();
        if settings::get(&conn, "episode_stills")
            .map_err(err)?
            .as_deref()
            == Some("off")
        {
            return Ok(());
        }
        (
            queries::episode_still_paths(&conn, title_id, season).map_err(err)?,
            settings::get(&conn, "proxy_url").map_err(err)?,
        )
    };
    if paths.is_empty() {
        return Ok(());
    }
    let http = mmovie_core::tmdb::http_client(proxy.as_deref()).map_err(err)?;
    let images = ImageCache::new(state.images_dir.clone());
    cache_stills_core(&paths, &http, &images).await;
    Ok(())
}
