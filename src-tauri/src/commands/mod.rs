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

    // Metadata in the background when a TMDB token is configured.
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
        let app2 = app.clone();
        tauri::async_runtime::spawn(async move {
            if let Ok(tmdb) = Tmdb::new(&token, &lang, proxy.as_deref()) {
                let images = ImageCache::new(images_dir);
                let app3 = app2.clone();
                let _ = enrich_pending(&db, &tmdb, &images, move |done, total| {
                    let _ = app3.emit("metadata-progress", (done, total));
                })
                .await;
                let _ = app2.emit("metadata-done", ());
            }
        });
    }
    Ok(stats)
}

#[tauri::command]
pub fn list_titles(
    state: State<'_, AppState>,
    kind: Option<String>,
    query: Option<String>,
    sort: Option<String>,
    limit: Option<i64>,
    offset: Option<i64>,
) -> Result<Vec<Title>, String> {
    let order = match sort.as_deref() {
        Some("year") => "year DESC, title",
        Some("added") => "added_at DESC, id DESC",
        Some("rating") => "tmdb_rating DESC",
        _ => "title COLLATE NOCASE",
    };
    let conn = state.lock_db();
    let sql = format!(
        "SELECT id, kind, title, original_title, year, tmdb_id, overview, tagline, \
         runtime_min, genres, cast_json, tmdb_rating, poster_path, backdrop_path, \
         match_status, added_at FROM titles \
         WHERE (?1 IS NULL OR kind = ?1) AND (?2 IS NULL OR title LIKE '%' || ?2 || '%') \
         ORDER BY {order} LIMIT ?3 OFFSET ?4"
    );
    let mut stmt = conn.prepare(&sql).map_err(err)?;
    let rows = stmt
        .query_map(
            rusqlite::params![
                kind,
                query.filter(|q| !q.is_empty()),
                limit.unwrap_or(200),
                offset.unwrap_or(0)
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
