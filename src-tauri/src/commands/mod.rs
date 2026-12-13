use crate::state::AppState;
use mmovie_core::db::models::{Library, Title};
use mmovie_core::db::queries;
use mmovie_core::images::ImageCache;
use mmovie_core::indexer::{index_files, IndexStats};
use mmovie_core::metadata::enrich_pending;
use mmovie_core::scanner::{FileSource, FsSource};
use mmovie_core::{settings, tmdb::Tmdb};
use std::collections::HashMap;
use tauri::{AppHandle, Emitter, State};

fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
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
    let _ = app.emit("scan-progress", ("listing", 0, 0));
    let files = FsSource {
        root: location.into(),
    }
    .list()
    .map_err(err)?;
    let stats = {
        let mut conn = state.lock_db();
        index_files(&mut conn, library_id, &files).map_err(err)?
    };
    let _ = app.emit("scan-progress", ("indexed", files.len(), files.len()));

    spawn_enrich(app, &state);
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
) -> Result<Vec<Title>, String> {
    let order = match sort.as_deref() {
        Some("year") => "t.year DESC, t.title",
        Some("added") => "t.added_at DESC, t.id DESC",
        Some("rating") => "t.tmdb_rating DESC",
        Some("personal") => "ud.rating DESC",
        _ => "t.title COLLATE NOCASE",
    };
    let conn = state.lock_db();
    let sql = format!(
        "SELECT t.id, t.kind, t.title, t.original_title, t.year, t.tmdb_id, t.overview, t.tagline, \
         t.runtime_min, t.genres, t.cast_json, t.tmdb_rating, t.poster_path, t.backdrop_path, \
         t.match_status, t.added_at FROM titles t \
         LEFT JOIN user_data ud ON ud.title_id = t.id \
         WHERE (?1 IS NULL OR t.kind = ?1) AND (?2 IS NULL OR t.title LIKE '%' || ?2 || '%') \
         AND (?5 IS NULL OR t.genres LIKE '%' || ?5 || '%') \
         AND (?6 IS NULL OR t.year >= ?6) AND (?7 IS NULL OR t.year <= ?7) \
         AND (?8 IS NULL OR EXISTS (SELECT 1 FROM files f JOIN watch_state w ON w.file_id = f.id \
              WHERE f.title_id = t.id AND w.is_watched = ?8)) \
         AND (?9 IS NULL OR ud.rating >= ?9) \
         AND (?10 IS NULL OR ?10 = 0 OR t.match_status != 'matched') \
         ORDER BY {order} LIMIT ?3 OFFSET ?4"
    );
    let mut stmt = conn.prepare(&sql).map_err(err)?;
    let rows = stmt
        .query_map(
            rusqlite::params![
                kind,
                query.filter(|q| !q.is_empty()),
                limit.unwrap_or(200),
                offset.unwrap_or(0),
                genre.filter(|g| !g.is_empty()),
                year_from,
                year_to,
                watched.map(|w| w as i64),
                min_personal,
                unmatched.map(|u| u as i64)
            ],
            |r| {
                Ok(Title {
                    id: r.get(0)?,
                    kind: r.get(1)?,
                    title: r.get(2)?,
                    original_title: r.get(3)?,
                    year: r.get(4)?,
                    tmdb_id: r.get(5)?,
                    overview: r.get(6)?,
                    tagline: r.get(7)?,
                    runtime_min: r.get(8)?,
                    genres: r.get(9)?,
                    cast_json: r.get(10)?,
                    tmdb_rating: r.get(11)?,
                    poster_path: r.get(12)?,
                    backdrop_path: r.get(13)?,
                    match_status: r.get(14)?,
                    added_at: r.get(15)?,
                })
            },
        )
        .map_err(err)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row.map_err(err)?);
    }
    Ok(out)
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
        })
        .collect())
}

#[tauri::command]
pub async fn fix_match(
    state: State<'_, AppState>,
    title_id: i64,
    tmdb_id: i64,
) -> Result<(), String> {
    let tmdb = tmdb_from_settings(&state)?;
    let images = ImageCache::new(state.images_dir.clone());
    mmovie_core::metadata::apply_manual_match(&state.db, &tmdb, &images, title_id, tmdb_id)
        .await
        .map_err(err)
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
    let _ = app.emit("scan-progress", ("indexed", files.len(), files.len()));
    spawn_enrich(app, &state);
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
    let conn = state.lock_db();
    conn.execute("DELETE FROM libraries WHERE id = ?1", [library_id])
        .map_err(err)?;
    Ok(())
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

fn spawn_enrich(app: AppHandle, state: &AppState) {
    let (token, lang, proxy) = {
        let conn = state.lock_db();
        (
            settings::get(&conn, "tmdb_token").ok().flatten(),
            settings::get(&conn, "tmdb_language")
                .ok()
                .flatten()
                .unwrap_or_else(|| "en-US".into()),
            settings::get(&conn, "proxy_url").ok().flatten(),
        )
    };
    if let Some(token) = token.filter(|t| !t.is_empty()) {
        let db = state.db.clone();
        let images_dir = state.images_dir.clone();
        tauri::async_runtime::spawn(async move {
            if let Ok(tmdb) = Tmdb::new(&token, &lang, proxy.as_deref()) {
                let images = ImageCache::new(images_dir);
                let app2 = app.clone();
                let result = enrich_pending(&db, &tmdb, &images, move |done, total| {
                    let _ = app2.emit("metadata-progress", (done, total));
                })
                .await;
                if let Err(e) = result {
                    let _ = app.emit("playback-error", format!("Metadata: {e}"));
                }
                let _ = app.emit("metadata-done", ());
            }
        });
    }
}

#[tauri::command]
pub fn fetch_metadata(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    spawn_enrich(app, &state);
    Ok(())
}
