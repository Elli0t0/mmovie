use super::models::{Franchise, HomeFeed, Library, TitleCard};
use crate::error::Result;
use rusqlite::{params, Connection, OptionalExtension};

/// Insert a library folder (or return the existing row for that location).
pub fn add_library(conn: &Connection, location: &str, label: Option<&str>) -> Result<i64> {
    conn.execute(
        "INSERT INTO libraries (location, label) VALUES (?1, ?2) \
         ON CONFLICT(location) DO UPDATE SET label = COALESCE(excluded.label, libraries.label)",
        params![location, label],
    )?;
    let id = conn.query_row(
        "SELECT id FROM libraries WHERE location = ?1",
        params![location],
        |r| r.get(0),
    )?;
    Ok(id)
}

pub fn list_libraries(conn: &Connection) -> Result<Vec<Library>> {
    let mut stmt =
        conn.prepare("SELECT id, location, label, added_at FROM libraries ORDER BY id")?;
    let rows = stmt.query_map([], |r| {
        Ok(Library {
            id: r.get(0)?,
            location: r.get(1)?,
            label: r.get(2)?,
            added_at: r.get(3)?,
        })
    })?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub fn get_library(conn: &Connection, id: i64) -> Result<Option<Library>> {
    let lib = conn
        .query_row(
            "SELECT id, location, label, added_at FROM libraries WHERE id = ?1",
            params![id],
            |r| {
                Ok(Library {
                    id: r.get(0)?,
                    location: r.get(1)?,
                    label: r.get(2)?,
                    added_at: r.get(3)?,
                })
            },
        )
        .optional()?;
    Ok(lib)
}

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct EpisodeRow {
    pub id: i64,
    pub season: i64,
    pub episode: i64,
    pub name: Option<String>,
    pub overview: Option<String>,
    pub still_path: Option<String>,
    pub runtime_min: Option<i64>,
    pub air_date: Option<String>,
    pub file_id: Option<i64>,
    pub progress_seconds: f64,
    pub duration_seconds: f64,
    pub is_watched: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct TitleDetails {
    pub title: super::models::Title,
    pub episodes: Vec<EpisodeRow>,
    pub file_id: Option<i64>,
    pub progress_seconds: f64,
    pub duration_seconds: f64,
    pub is_watched: bool,
    pub rating: Option<f64>,
    pub notes: Option<String>,
    pub favorite: bool,
    pub watchlist: bool,
    pub collection_ids: Vec<i64>,
}

pub fn get_title_details(conn: &Connection, title_id: i64) -> Result<Option<TitleDetails>> {
    let title = conn
        .query_row(
            "SELECT id, kind, title, original_title, year, tmdb_id, overview, tagline, \
             runtime_min, genres, cast_json, tmdb_rating, poster_path, backdrop_path, \
             match_status, added_at, release_date, franchise_id, franchise_name, ambient_rgb, imdb_id, imdb_rating FROM titles WHERE id = ?1",
            params![title_id],
            |r| {
                Ok(super::models::Title {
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
                    release_date: r.get(16)?,
                    franchise_id: r.get(17)?,
                    franchise_name: r.get(18)?,
                ambient_rgb: r.get(19)?,
                imdb_id: r.get::<_, Option<String>>(20)?.filter(|v| !v.is_empty()),
                imdb_rating: r.get(21)?,
                })
            },
        )
        .optional()?;
    let Some(title) = title else { return Ok(None) };

    let mut episodes = Vec::new();
    {
        let mut stmt = conn.prepare(
            "SELECT e.id, e.season, e.episode, e.name, e.overview, e.still_path, \
             e.runtime_min, f.id, COALESCE(w.progress_seconds,0), \
             COALESCE(w.duration_seconds,0), COALESCE(w.is_watched,0), e.air_date \
             FROM episodes e LEFT JOIN files f ON f.id = ( \
               SELECT MIN(f2.id) FROM files f2 \
               WHERE f2.episode_id = e.id AND f2.missing = 0) \
             LEFT JOIN watch_state w ON w.file_id = f.id \
             WHERE e.series_id = ?1 ORDER BY e.season, e.episode",
        )?;
        let rows = stmt.query_map(params![title_id], |r| {
            Ok(EpisodeRow {
                id: r.get(0)?,
                season: r.get(1)?,
                episode: r.get(2)?,
                name: r.get(3)?,
                overview: r.get(4)?,
                still_path: r.get(5)?,
                runtime_min: r.get(6)?,
                file_id: r.get(7)?,
                progress_seconds: r.get(8)?,
                duration_seconds: r.get(9)?,
                is_watched: r.get::<_, i64>(10)? != 0,
                air_date: r.get(11)?,
            })
        })?;
        for row in rows {
            episodes.push(row?);
        }
    }

    let (file_id, progress, duration, watched) = conn
        .query_row(
            "SELECT f.id, COALESCE(w.progress_seconds,0), COALESCE(w.duration_seconds,0), \
             COALESCE(w.is_watched,0) FROM files f \
             LEFT JOIN watch_state w ON w.file_id = f.id \
             WHERE f.title_id = ?1 AND f.missing = 0 ORDER BY f.id LIMIT 1",
            params![title_id],
            |r| {
                Ok((
                    r.get::<_, Option<i64>>(0)?,
                    r.get::<_, f64>(1)?,
                    r.get::<_, f64>(2)?,
                    r.get::<_, i64>(3)? != 0,
                ))
            },
        )
        .optional()?
        .unwrap_or((None, 0.0, 0.0, false));

    let (rating, notes, favorite, watchlist) = conn
        .query_row(
            "SELECT rating, notes, favorite, watchlist FROM user_data WHERE title_id = ?1",
            params![title_id],
            |r| {
                Ok((
                    r.get::<_, Option<f64>>(0)?,
                    r.get::<_, Option<String>>(1)?,
                    r.get::<_, i64>(2)? != 0,
                    r.get::<_, i64>(3)? != 0,
                ))
            },
        )
        .optional()?
        .unwrap_or((None, None, false, false));

    let mut collection_ids = Vec::new();
    {
        let mut stmt =
            conn.prepare("SELECT collection_id FROM collection_items WHERE title_id = ?1")?;
        let rows = stmt.query_map(params![title_id], |r| r.get::<_, i64>(0))?;
        for row in rows {
            collection_ids.push(row?);
        }
    }

    Ok(Some(TitleDetails {
        title,
        episodes,
        file_id,
        progress_seconds: progress,
        duration_seconds: duration,
        is_watched: watched,
        rating,
        notes,
        favorite,
        watchlist,
        collection_ids,
    }))
}

pub fn set_user_data(
    conn: &Connection,
    title_id: i64,
    rating: Option<f64>,
    notes: Option<&str>,
    favorite: bool,
) -> Result<()> {
    conn.execute(
        "INSERT INTO user_data (title_id, rating, notes, favorite) VALUES (?1,?2,?3,?4) \
         ON CONFLICT(title_id) DO UPDATE SET rating=excluded.rating, \
         notes=excluded.notes, favorite=excluded.favorite",
        params![title_id, rating, notes, favorite as i64],
    )?;
    Ok(())
}

/// Insert a diary row for a file (title resolved via movie/episode link).
pub fn log_watch(conn: &Connection, file_id: i64) -> Result<()> {
    conn.execute(
        "INSERT INTO watch_log (title_id, file_id) \
         SELECT COALESCE(f.title_id, e.series_id), f.id FROM files f \
         LEFT JOIN episodes e ON e.id = f.episode_id \
         WHERE f.id = ?1 AND COALESCE(f.title_id, e.series_id) IS NOT NULL",
        params![file_id],
    )?;
    Ok(())
}

pub fn was_watched(conn: &Connection, file_id: i64) -> bool {
    conn.query_row(
        "SELECT COALESCE(is_watched,0) FROM watch_state WHERE file_id = ?1",
        params![file_id],
        |r| r.get::<_, i64>(0),
    )
    .map(|v| v == 1)
    .unwrap_or(false)
}

fn set_file_watched_inner(conn: &Connection, file_id: i64, watched: bool, log: bool) -> Result<()> {
    let already = watched && was_watched(conn, file_id);
    conn.execute(
        "INSERT INTO watch_state (file_id, is_watched, progress_seconds, last_played_at) \
         VALUES (?1,?2,0,unixepoch()) \
         ON CONFLICT(file_id) DO UPDATE SET is_watched=excluded.is_watched, \
         last_played_at = unixepoch(), \
         progress_seconds = CASE WHEN excluded.is_watched=1 THEN 0 ELSE progress_seconds END",
        params![file_id, watched as i64],
    )?;
    if watched && !already && log {
        log_watch(conn, file_id)?;
    } else if !watched {
        // Accidental toggle: drop the diary row created in the last
        // 10 minutes (older history stays).
        conn.execute(
            "DELETE FROM watch_log WHERE id = ( \
               SELECT id FROM watch_log WHERE file_id = ?1 \
               ORDER BY id DESC LIMIT 1) \
             AND watched_at > unixepoch() - 600",
            params![file_id],
        )?;
    }
    Ok(())
}

pub fn set_file_watched(conn: &Connection, file_id: i64, watched: bool) -> Result<()> {
    set_file_watched_inner(conn, file_id, watched, true)
}

#[derive(Debug, Clone, Serialize)]
pub struct WatchLogEntry {
    pub id: i64,
    pub title_id: i64,
    pub title: String,
    pub kind: String,
    pub poster_path: Option<String>,
    pub year: Option<i64>,
    pub rating: Option<f64>,
    pub season: Option<i64>,
    pub episode: Option<i64>,
    pub watched_at: i64,
}

pub fn list_watch_log(conn: &Connection, limit: i64) -> Result<Vec<WatchLogEntry>> {
    let mut stmt = conn.prepare(
        "SELECT w.id, w.title_id, t.title, t.kind, t.poster_path, t.year, ud.rating, \
                e.season, e.episode, w.watched_at \
         FROM watch_log w JOIN titles t ON t.id = w.title_id \
         LEFT JOIN user_data ud ON ud.title_id = t.id \
         LEFT JOIN files f ON f.id = w.file_id \
         LEFT JOIN episodes e ON e.id = f.episode_id \
         ORDER BY w.watched_at DESC, w.id DESC LIMIT ?1",
    )?;
    let rows = stmt.query_map(params![limit], |r| {
        Ok(WatchLogEntry {
            id: r.get(0)?,
            title_id: r.get(1)?,
            title: r.get(2)?,
            kind: r.get(3)?,
            poster_path: r.get(4)?,
            year: r.get(5)?,
            rating: r.get(6)?,
            season: r.get(7)?,
            episode: r.get(8)?,
            watched_at: r.get(9)?,
        })
    })?;
    Ok(rows.collect::<std::result::Result<_, _>>()?)
}

#[derive(Debug, Clone, Serialize)]
pub struct GenreCount {
    pub genre: String,
    pub count: i64,
}
#[derive(Debug, Clone, Serialize)]
pub struct DayCount {
    pub day: String,
    pub count: i64,
}
#[derive(Debug, Clone, Serialize)]
pub struct RecapStats {
    pub total: i64,
    pub movies: i64,
    pub episodes: i64,
    pub minutes: i64,
    pub distinct_titles: i64,
    pub avg_rating: Option<f64>,
    pub rated: i64,
    pub favorites: i64,
    pub genres: Vec<GenreCount>,
    pub histogram: Vec<i64>,
    pub days: Vec<DayCount>,
}

pub fn recap_stats(conn: &Connection) -> Result<RecapStats> {
    let (total, movies, episodes, minutes, distinct_titles): (i64,i64,i64,i64,i64) = conn.query_row(
        "SELECT count(*),          COALESCE(sum(t.kind='movie'),0), COALESCE(sum(t.kind='series'),0),          COALESCE(sum(COALESCE(e.runtime_min, t.runtime_min, 0)),0),          count(DISTINCT w.title_id)          FROM watch_log w JOIN titles t ON t.id=w.title_id          LEFT JOIN files f ON f.id=w.file_id          LEFT JOIN episodes e ON e.id=f.episode_id", [], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?)))?;
    let (avg_rating, rated, favorites): (Option<f64>, i64, i64) = conn.query_row(
        "SELECT avg(ud.rating), count(ud.rating), COALESCE(sum(ud.favorite),0)          FROM user_data ud WHERE ud.title_id IN (SELECT DISTINCT title_id FROM watch_log)",
        [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
    let mut genres = Vec::new();
    {
        let mut stmt = conn.prepare(
            "SELECT j.value, count(*) c FROM watch_log w JOIN titles t ON t.id=w.title_id,              json_each(t.genres) j WHERE t.genres IS NOT NULL              GROUP BY j.value ORDER BY c DESC, j.value LIMIT 8")?;
        let rows = stmt.query_map([], |r| {
            Ok(GenreCount {
                genre: r.get(0)?,
                count: r.get(1)?,
            })
        })?;
        for row in rows {
            genres.push(row?);
        }
    }
    let mut histogram = vec![0i64; 5];
    {
        let mut stmt = conn.prepare(
            "SELECT CAST(round(ud.rating/2.0) AS INTEGER) stars, count(*)              FROM user_data ud WHERE ud.rating IS NOT NULL              AND ud.title_id IN (SELECT DISTINCT title_id FROM watch_log) GROUP BY stars")?;
        let rows = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)))?;
        for row in rows {
            let (stars, c) = row?;
            if (1..=5).contains(&stars) {
                histogram[(stars - 1) as usize] = c;
            }
        }
    }
    let mut days = Vec::new();
    {
        let mut stmt = conn.prepare(
            "SELECT date(watched_at,'unixepoch','localtime') d, count(*) FROM watch_log              WHERE watched_at >= unixepoch('now','-182 days') GROUP BY d ORDER BY d")?;
        let rows = stmt.query_map([], |r| {
            Ok(DayCount {
                day: r.get(0)?,
                count: r.get(1)?,
            })
        })?;
        for row in rows {
            days.push(row?);
        }
    }
    Ok(RecapStats {
        total,
        movies,
        episodes,
        minutes,
        distinct_titles,
        avg_rating,
        rated,
        favorites,
        genres,
        histogram,
        days,
    })
}

/// Raw TMDB still paths for one season (Phase E cache_stills).
pub fn episode_still_paths(conn: &Connection, title_id: i64, season: i64) -> Result<Vec<String>> {
    let mut stmt = conn.prepare(
        "SELECT still_path FROM episodes \
         WHERE series_id = ?1 AND season = ?2 AND still_path IS NOT NULL \
         ORDER BY episode",
    )?;
    let rows = stmt.query_map(params![title_id, season], |r| r.get::<_, String>(0))?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub fn set_files_watched(conn: &mut Connection, file_ids: &[i64], watched: bool) -> Result<()> {
    let tx = conn.transaction()?;
    for id in file_ids {
        // Bulk mark = filling in history, not "watched just now":
        // no watch_log rows (no Diary/Recap burst).
        set_file_watched_inner(&tx, *id, watched, false)?;
    }
    tx.commit()?;
    Ok(())
}

#[derive(Debug, Clone, Serialize)]
pub struct Collection {
    pub id: i64,
    pub name: String,
    pub title_ids: Vec<i64>,
}

pub fn list_collections(conn: &Connection) -> Result<Vec<Collection>> {
    let mut out = Vec::new();
    let mut stmt = conn.prepare("SELECT id, name FROM collections ORDER BY name")?;
    let rows = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
    let mut cols = Vec::new();
    for row in rows {
        cols.push(row?);
    }
    drop(stmt);
    for (id, name) in cols {
        let mut stmt = conn.prepare(
            "SELECT title_id FROM collection_items WHERE collection_id=?1 ORDER BY position, title_id",
        )?;
        let rows = stmt.query_map(params![id], |r| r.get::<_, i64>(0))?;
        let mut title_ids = Vec::new();
        for row in rows {
            title_ids.push(row?);
        }
        out.push(Collection {
            id,
            name,
            title_ids,
        });
    }
    Ok(out)
}

pub fn create_collection(conn: &Connection, name: &str) -> Result<i64> {
    conn.execute("INSERT INTO collections (name) VALUES (?1)", params![name])?;
    Ok(conn.last_insert_rowid())
}

pub fn delete_collection(conn: &Connection, id: i64) -> Result<()> {
    conn.execute("DELETE FROM collections WHERE id=?1", params![id])?;
    Ok(())
}

pub fn set_collection_item(
    conn: &Connection,
    collection_id: i64,
    title_id: i64,
    present: bool,
) -> Result<()> {
    if present {
        conn.execute(
            "INSERT OR IGNORE INTO collection_items (collection_id, title_id) VALUES (?1,?2)",
            params![collection_id, title_id],
        )?;
    } else {
        conn.execute(
            "DELETE FROM collection_items WHERE collection_id=?1 AND title_id=?2",
            params![collection_id, title_id],
        )?;
    }
    Ok(())
}

#[derive(Debug, Clone, Serialize)]
pub struct ContinueItem {
    pub file_id: i64,
    pub title_id: i64,
    pub title: String,
    pub poster_path: Option<String>,
    pub backdrop_path: Option<String>,
    pub season: Option<i64>,
    pub episode: Option<i64>,
    pub progress_seconds: f64,
    pub duration_seconds: f64,
    pub last_played_at: i64,
}

/// Continue Watching: in-progress items merged with next-up episodes.
pub fn continue_watching(conn: &Connection) -> Result<Vec<ContinueItem>> {
    let mut items = Vec::new();
    {
        let mut stmt = conn.prepare(
            "SELECT f.id, t.id, t.title, t.poster_path, t.backdrop_path, \
             e.season, e.episode, w.progress_seconds, w.duration_seconds, \
             COALESCE(w.last_played_at,0) \
             FROM watch_state w \
             JOIN files f ON f.id = w.file_id AND f.missing = 0 \
             LEFT JOIN episodes e ON e.id = f.episode_id \
             JOIN titles t ON t.id = COALESCE(f.title_id, e.series_id) \
             WHERE w.is_watched = 0 AND w.progress_seconds > 30 \
             ORDER BY w.last_played_at DESC LIMIT 20",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(ContinueItem {
                file_id: r.get(0)?,
                title_id: r.get(1)?,
                title: r.get(2)?,
                poster_path: r.get(3)?,
                backdrop_path: r.get(4)?,
                season: r.get(5)?,
                episode: r.get(6)?,
                progress_seconds: r.get(7)?,
                duration_seconds: r.get(8)?,
                last_played_at: r.get(9)?,
            })
        })?;
        for row in rows {
            items.push(row?);
        }
    }
    {
        // Next-up: series whose most recently played episode is watched.
        let mut stmt = conn.prepare(
            "WITH last_played AS ( \
               SELECT e.series_id, e.season, e.episode, w.is_watched, w.last_played_at, \
                      ROW_NUMBER() OVER (PARTITION BY e.series_id \
                                         ORDER BY w.last_played_at DESC, \
                                                  e.season DESC, e.episode DESC) AS rn \
               FROM watch_state w \
               JOIN files f ON f.id = w.file_id \
               JOIN episodes e ON e.id = f.episode_id \
               WHERE w.last_played_at IS NOT NULL \
             ), candidates AS ( \
               SELECT l.series_id, f.id AS file_id, e.season, e.episode, l.last_played_at, \
                      ROW_NUMBER() OVER (PARTITION BY l.series_id \
                                         ORDER BY e.season, e.episode) AS n \
               FROM last_played l \
               JOIN episodes e ON e.series_id = l.series_id AND e.season > 0 \
                              AND (e.season, e.episode) > (l.season, l.episode) \
               JOIN files f ON f.episode_id = e.id AND f.missing = 0 \
               LEFT JOIN watch_state w2 ON w2.file_id = f.id \
               WHERE l.rn = 1 AND l.is_watched = 1 \
                 AND COALESCE(w2.is_watched, 0) = 0 \
             ) \
             SELECT c.file_id, t.id, t.title, t.poster_path, t.backdrop_path, \
                    c.season, c.episode, c.last_played_at \
             FROM candidates c JOIN titles t ON t.id = c.series_id WHERE c.n = 1",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(ContinueItem {
                file_id: r.get(0)?,
                title_id: r.get(1)?,
                title: r.get(2)?,
                poster_path: r.get(3)?,
                backdrop_path: r.get(4)?,
                season: r.get(5)?,
                episode: r.get(6)?,
                progress_seconds: 0.0,
                duration_seconds: 0.0,
                last_played_at: r.get::<_, Option<i64>>(7)?.unwrap_or(0),
            })
        })?;
        for row in rows {
            items.push(row?);
        }
    }
    items.sort_by_key(|i| std::cmp::Reverse(i.last_played_at));
    items.truncate(20);
    Ok(items)
}

pub fn rename_collection(conn: &Connection, id: i64, name: &str) -> Result<()> {
    conn.execute(
        "UPDATE collections SET name=?2 WHERE id=?1",
        params![id, name],
    )?;
    Ok(())
}

/// Set item order: title_ids in desired order, positions 0..n.
pub fn reorder_collection(conn: &Connection, id: i64, title_ids: &[i64]) -> Result<()> {
    for (pos, title_id) in title_ids.iter().enumerate() {
        conn.execute(
            "UPDATE collection_items SET position=?3 WHERE collection_id=?1 AND title_id=?2",
            params![id, title_id, pos as i64],
        )?;
    }
    Ok(())
}

/// Delete episodes/titles left without any file row (ghosts after a
/// library removal). Files flagged `missing = 1` still count, so their
/// titles survive. Returns rows deleted.
pub fn prune_orphans(conn: &Connection) -> Result<usize> {
    let mut n = 0;
    n += conn.execute(
        "DELETE FROM episodes WHERE id NOT IN \
         (SELECT episode_id FROM files WHERE episode_id IS NOT NULL)",
        [],
    )?;
    n += conn.execute(
        "DELETE FROM titles WHERE kind = 'movie' AND id NOT IN \
         (SELECT title_id FROM files WHERE title_id IS NOT NULL)",
        [],
    )?;
    n += conn.execute(
        "DELETE FROM titles WHERE kind = 'series' AND id NOT IN \
         (SELECT series_id FROM episodes)",
        [],
    )?;
    Ok(n)
}

/// Remove a library, its files (cascade) and any titles/episodes that
/// no longer have files in another library.
pub fn remove_library(conn: &mut Connection, id: i64) -> Result<()> {
    let tx = conn.transaction()?;
    tx.execute("DELETE FROM libraries WHERE id = ?1", [id])?;
    prune_orphans(&tx)?;
    tx.commit()?;
    Ok(())
}

fn like_escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}

#[derive(Debug, Default, Clone)]
pub struct ListTitlesParams {
    pub kind: Option<String>,
    pub query: Option<String>,
    pub sort: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
    pub genre: Option<String>,
    pub year_from: Option<i64>,
    pub year_to: Option<i64>,
    pub watched: Option<bool>,
    pub min_personal: Option<f64>,
    pub unmatched: Option<bool>,
    pub favorite: Option<bool>,
    pub runtime_min: Option<i64>,
    pub runtime_max: Option<i64>,
    pub include_hidden: bool,
}

/// Columns for `TitleCard`, in mapper order. Prefix `t.` assumed.
const CARD_COLS: &str = "t.id, t.kind, t.title, t.year, t.runtime_min, t.tmdb_rating, \
     t.imdb_rating, t.poster_path, t.backdrop_path, t.match_status, t.added_at, t.tagline";

fn card_from_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<TitleCard> {
    Ok(TitleCard {
        id: r.get(0)?,
        kind: r.get(1)?,
        title: r.get(2)?,
        year: r.get(3)?,
        runtime_min: r.get(4)?,
        tmdb_rating: r.get(5)?,
        imdb_rating: r.get(6)?,
        poster_path: r.get(7)?,
        backdrop_path: r.get(8)?,
        match_status: r.get(9)?,
        added_at: r.get(10)?,
        tagline: r.get(11)?,
    })
}

fn query_cards(
    conn: &Connection,
    sql: &str,
    params: &[&dyn rusqlite::ToSql],
) -> Result<Vec<TitleCard>> {
    let mut stmt = conn.prepare(sql)?;
    let rows = stmt.query_map(params, card_from_row)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub fn list_titles(conn: &Connection, p: &ListTitlesParams) -> Result<Vec<TitleCard>> {
    let order = match p.sort.as_deref() {
        Some("year") => "t.year IS NULL, t.year DESC, t.title COLLATE NOCASE, t.id",
        Some("added") => "t.added_at DESC, t.id DESC",
        Some("rating") => "t.tmdb_rating IS NULL, t.tmdb_rating DESC, t.id",
        Some("personal") => "ud.rating IS NULL, ud.rating DESC, t.id",
        _ => "t.title COLLATE NOCASE, t.id",
    };
    let sql = format!(
        "SELECT {CARD_COLS} FROM titles t \
         LEFT JOIN user_data ud ON ud.title_id = t.id \
         WHERE (?1 IS NULL OR t.kind = ?1) \
         AND (?2 IS NULL OR t.title LIKE '%' || ?2 || '%' ESCAPE '\\' \
              OR t.original_title LIKE '%' || ?2 || '%' ESCAPE '\\') \
         AND (?5 IS NULL OR t.genres LIKE '%\"' || ?5 || '\"%' ESCAPE '\\') \
         AND (?6 IS NULL OR t.year >= ?6) AND (?7 IS NULL OR t.year <= ?7) \
         AND EXISTS (SELECT 1 FROM title_files tf WHERE tf.title_id = t.id) \
         AND (?8 IS NULL \
              OR (?8 = 1 AND NOT EXISTS (SELECT 1 FROM title_files tf \
                    LEFT JOIN watch_state w ON w.file_id = tf.file_id \
                    WHERE tf.title_id = t.id AND COALESCE(w.is_watched, 0) = 0)) \
              OR (?8 = 0 AND EXISTS (SELECT 1 FROM title_files tf \
                    LEFT JOIN watch_state w ON w.file_id = tf.file_id \
                    WHERE tf.title_id = t.id AND COALESCE(w.is_watched, 0) = 0))) \
         AND (?9 IS NULL OR ud.rating >= ?9) \
         AND (?10 IS NULL OR ?10 = 0 OR t.match_status IN ('pending', 'not_found')) \
         AND (?11 IS NULL OR COALESCE(ud.favorite, 0) = ?11) \
         AND (?12 IS NULL OR t.runtime_min >= ?12) \
         AND (?13 IS NULL OR t.runtime_min <= ?13) \
         AND (?14 = 1 OR t.hidden = 0) \
         ORDER BY {order} LIMIT ?3 OFFSET ?4"
    );
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(
        params![
            p.kind,
            p.query
                .as_deref()
                .filter(|q| !q.is_empty())
                .map(like_escape),
            p.limit.unwrap_or(200),
            p.offset.unwrap_or(0),
            p.genre
                .as_deref()
                .filter(|g| !g.is_empty())
                .map(like_escape),
            p.year_from,
            p.year_to,
            p.watched.map(|w| w as i64),
            p.min_personal,
            p.unmatched.map(|u| u as i64),
            p.favorite.map(|f| f as i64),
            p.runtime_min,
            p.runtime_max,
            p.include_hidden as i64,
        ],
        card_from_row,
    )?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

/// One-call Home payload (Phase 1.2): replaces five `list_titles`
/// round-trips (incl. a 1000-row full-Title fetch) with slim cards.
pub fn home_feed(conn: &Connection) -> Result<HomeFeed> {
    let today: String = conn.query_row("SELECT date('now', 'localtime')", [], |r| r.get(0))?;
    home_feed_on(conn, &today)
}

/// `today` is a local `YYYY-MM-DD` date (split out for tests).
fn home_feed_on(conn: &Connection, today: &str) -> Result<HomeFeed> {
    let recent = |kind: &str| {
        list_titles(
            conn,
            &ListTitlesParams {
                kind: Some(kind.into()),
                sort: Some("added".into()),
                limit: Some(20),
                ..Default::default()
            },
        )
    };
    let favorites = list_titles(
        conn,
        &ListTitlesParams {
            favorite: Some(true),
            sort: Some("added".into()),
            limit: Some(20),
            ..Default::default()
        },
    )?;
    let available = "EXISTS (SELECT 1 FROM title_files tf WHERE tf.title_id = t.id)";
    let mosaic = query_cards(
        conn,
        &format!(
            "SELECT {CARD_COLS} FROM titles t WHERE {available} AND t.hidden = 0 \
             ORDER BY t.backdrop_path IS NULL, t.added_at DESC, t.id DESC LIMIT 12"
        ),
        &[],
    )?;
    let hero = query_cards(
        conn,
        &format!(
            "SELECT {CARD_COLS} FROM titles t WHERE {available} AND t.hidden = 0 \
             AND t.backdrop_path IS NOT NULL \
             AND t.match_status IN ('matched', 'manual') \
             ORDER BY t.added_at DESC, t.id DESC LIMIT 5"
        ),
        &[],
    )?;
    let pool = query_cards(
        conn,
        &format!(
            "SELECT {CARD_COLS} FROM titles t WHERE {available} AND t.hidden = 0 \
             AND t.poster_path IS NOT NULL \
             AND t.match_status IN ('matched', 'manual') ORDER BY t.id"
        ),
        &[],
    )?;
    // Deterministic by date (same hash the UI used before).
    let film_of_day = if pool.is_empty() {
        None
    } else {
        let mut h: u32 = 0;
        for c in today.bytes() {
            h = h.wrapping_mul(31).wrapping_add(c as u32);
        }
        Some(pool[(h as usize) % pool.len()].clone())
    };
    let mmdd = today.get(5..10).unwrap_or("");
    let on_this_day = query_cards(
        conn,
        &format!(
            "SELECT {CARD_COLS} FROM titles t WHERE {available} AND t.hidden = 0 \
             AND substr(t.release_date, 6, 5) = ?1 \
             ORDER BY t.added_at DESC, t.id DESC LIMIT 20"
        ),
        &[&mmdd],
    )?;
    Ok(HomeFeed {
        recent_movies: recent("movie")?,
        recent_series: recent("series")?,
        favorites,
        mosaic,
        hero,
        film_of_day,
        on_this_day,
    })
}

/// Diagnostics counts (Step 7 A6). Null counts are scoped to matched
/// titles — unmatched rows legitimately have no year/poster yet, and
/// `year_null` must be able to reach 0.
#[derive(Debug, Clone, Serialize)]
pub struct LibraryHealth {
    pub total: i64,
    pub matched: i64,
    pub year_null: i64,
    pub release_date_null: i64,
    pub poster_null: i64,
    pub imdb_null: i64,
    pub hidden: i64,
    pub not_found: i64,
    pub last_repair_repaired: Option<i64>,
    pub last_repair_failed: Option<i64>,
    pub last_repair_at: Option<i64>,
}

pub fn library_health(conn: &Connection) -> Result<LibraryHealth> {
    let (total, matched, year_null, release_date_null, poster_null, imdb_null, hidden, not_found) =
        conn.query_row(
            "SELECT count(*), \
             COALESCE(sum(match_status IN ('matched','manual')),0), \
             COALESCE(sum(match_status IN ('matched','manual') AND year IS NULL),0), \
             COALESCE(sum(match_status IN ('matched','manual') AND release_date IS NULL),0), \
             COALESCE(sum(match_status IN ('matched','manual') AND poster_path IS NULL),0), \
             COALESCE(sum(match_status IN ('matched','manual') AND imdb_id IS NULL),0), \
             COALESCE(sum(hidden=1),0), \
             COALESCE(sum(match_status='not_found'),0) FROM titles",
            [],
            |r| {
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                    r.get(6)?,
                    r.get(7)?,
                ))
            },
        )?;
    let setting_i64 = |key: &str| -> Result<Option<i64>> {
        Ok(crate::settings::get(conn, key)?.and_then(|v| v.parse().ok()))
    };
    Ok(LibraryHealth {
        total,
        matched,
        year_null,
        release_date_null,
        poster_null,
        imdb_null,
        hidden,
        not_found,
        last_repair_repaired: setting_i64("last_repair_repaired")?,
        last_repair_failed: setting_i64("last_repair_failed")?,
        last_repair_at: setting_i64("last_repair_at")?,
    })
}

/// Record the last metadata-repair summary for Diagnostics (A6).
pub fn record_repair(conn: &Connection, repaired: usize, failed: usize) -> Result<()> {
    crate::settings::set(conn, "last_repair_repaired", &repaired.to_string())?;
    crate::settings::set(conn, "last_repair_failed", &failed.to_string())?;
    let now: i64 = conn.query_row("SELECT unixepoch()", [], |r| r.get(0))?;
    crate::settings::set(conn, "last_repair_at", &now.to_string())
}

pub fn set_title_hidden(conn: &Connection, title_id: i64, hidden: bool) -> Result<()> {
    conn.execute(
        "UPDATE titles SET hidden = ?1 WHERE id = ?2",
        params![hidden as i64, title_id],
    )?;
    Ok(())
}

/// Hidden titles for Settings restore (even without available files).
pub fn list_hidden_titles(conn: &Connection) -> Result<Vec<TitleCard>> {
    query_cards(
        conn,
        &format!(
            "SELECT {CARD_COLS} FROM titles t WHERE t.hidden = 1 \
             ORDER BY t.title COLLATE NOCASE, t.id"
        ),
        &[],
    )
}

/// Fill `year` from `release_date` for matched rows missing it.
/// Returns (filled, still_missing_both) — the latter need a network
/// metadata refresh (repair pass picks them up via `year IS NULL`).
pub fn repair_missing_years(conn: &Connection) -> Result<(usize, usize)> {
    let filled = conn.execute(
        "UPDATE titles SET year = CAST(substr(release_date, 1, 4) AS INTEGER) \
         WHERE match_status IN ('matched', 'manual') AND year IS NULL \
           AND release_date IS NOT NULL AND length(release_date) >= 4",
        [],
    )?;
    let missing: i64 = conn.query_row(
        "SELECT COUNT(*) FROM titles WHERE match_status IN ('matched', 'manual') \
           AND year IS NULL AND release_date IS NULL",
        [],
        |r| r.get(0),
    )?;
    Ok((filled, missing as usize))
}

/// One-shot after the apostrophe fix: reset `not_found` to `pending`
/// exactly once (flag in settings), so enrich retries them. Returns
/// rows reset (0 on later runs).
pub fn rematch_v2_once(conn: &Connection) -> Result<usize> {
    if crate::settings::get(conn, "rematch_v2_done")?.is_some() {
        return Ok(0);
    }
    let n = conn.execute(
        "UPDATE titles SET match_status = 'pending' \
         WHERE match_status = 'not_found' AND hidden = 0",
        [],
    )?;
    crate::settings::set(conn, "rematch_v2_done", "1")?;
    Ok(n)
}

/// Distinct genres across all titles (from the JSON array in `titles.genres`).
pub fn list_genres(conn: &Connection) -> Result<Vec<String>> {
    let mut stmt = conn.prepare(
        "SELECT DISTINCT j.value FROM titles t, json_each(t.genres) j \
         WHERE t.genres IS NOT NULL ORDER BY j.value",
    )?;
    let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

/// Franchises (TMDB collections) with >= 2 titles that have an available
/// file. Titles sorted by release year; `next_title_id` is the first
/// unwatched one (a file with no watched state) in that order.
pub fn list_franchises(conn: &Connection) -> Result<Vec<Franchise>> {
    let mut stmt = conn.prepare(
        "SELECT t.franchise_id, t.franchise_name, t.id, \
         EXISTS (SELECT 1 FROM title_files tf \
                 LEFT JOIN watch_state w ON w.file_id = tf.file_id \
                 WHERE tf.title_id = t.id AND COALESCE(w.is_watched, 0) = 0) \
         FROM titles t \
         WHERE t.franchise_id IS NOT NULL \
         AND EXISTS (SELECT 1 FROM title_files tf WHERE tf.title_id = t.id) \
         ORDER BY t.franchise_name COLLATE NOCASE, t.franchise_id, \
                  t.year IS NULL, t.year, t.release_date, t.title COLLATE NOCASE, t.id",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok((
            r.get::<_, i64>(0)?,
            r.get::<_, Option<String>>(1)?,
            r.get::<_, i64>(2)?,
            r.get::<_, bool>(3)?,
        ))
    })?;
    let mut out: Vec<Franchise> = Vec::new();
    for row in rows {
        let (fid, name, tid, unwatched) = row?;
        match out
            .last_mut()
            .filter(|f: &&mut Franchise| f.franchise_id == fid)
        {
            Some(f) => {
                f.title_ids.push(tid);
                if f.next_title_id.is_none() && unwatched {
                    f.next_title_id = Some(tid);
                }
            }
            None => out.push(Franchise {
                franchise_id: fid,
                name: name.unwrap_or_default(),
                title_ids: vec![tid],
                next_title_id: unwatched.then_some(tid),
            }),
        }
    }
    out.retain(|f| f.title_ids.len() >= 2);
    Ok(out)
}

// ---- G7: watchlist + Letterboxd import ----

/// Toggle the watchlist flag (creates the user_data row if needed;
/// rating/notes/favorite are left untouched).
pub fn set_watchlist(conn: &Connection, title_id: i64, on: bool) -> Result<()> {
    conn.execute(
        "INSERT INTO user_data (title_id, watchlist) VALUES (?1, ?2) \
         ON CONFLICT(title_id) DO UPDATE SET watchlist = excluded.watchlist",
        params![title_id, on as i64],
    )?;
    Ok(())
}

/// Watchlisted titles that have an available file, title order
/// (user_data has no timestamp column).
pub fn list_watchlist(conn: &Connection) -> Result<Vec<TitleCard>> {
    query_cards(
        conn,
        &format!(
            "SELECT {CARD_COLS} FROM titles t \
             JOIN user_data ud ON ud.title_id = t.id AND ud.watchlist = 1 \
             WHERE t.hidden = 0 AND EXISTS (SELECT 1 FROM title_files tf WHERE tf.title_id = t.id) \
             ORDER BY t.title COLLATE NOCASE, t.id"
        ),
        &[],
    )
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct ImportedEntry {
    pub id: i64,
    pub name: String,
    pub year: Option<i64>,
    pub uri: Option<String>,
    /// Library title matched live by title + year; None = not in library.
    pub title_id: Option<i64>,
    pub poster_path: Option<String>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct ImportSummary {
    pub imported: usize,
    pub owned: usize,
    pub not_in_library: usize,
}

/// Minimal RFC-4180 CSV row splitter: quoted fields, "" escapes,
/// commas/newlines inside quotes, CRLF.
fn parse_csv_rows(text: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut chars = text.trim_start_matches('\u{feff}').chars().peekable();
    let mut in_quotes = false;
    while let Some(c) = chars.next() {
        if in_quotes {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    field.push('"');
                    chars.next();
                } else {
                    in_quotes = false;
                }
            } else {
                field.push(c);
            }
        } else {
            match c {
                '"' if field.is_empty() => in_quotes = true,
                ',' => row.push(std::mem::take(&mut field)),
                '\n' => {
                    row.push(std::mem::take(&mut field));
                    rows.push(std::mem::take(&mut row));
                }
                '\r' => {}
                _ => field.push(c),
            }
        }
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    rows
}

/// Parse a Letterboxd CSV export (watchlist.csv / watched.csv /
/// ratings.csv): header row with Name, Year, Letterboxd URI columns
/// in any position. Returns (name, year, uri) per non-empty row.
/// One parsed Letterboxd row: (name, year, uri).
pub type LetterboxdRow = (String, Option<i64>, Option<String>);

pub fn parse_letterboxd_csv(text: &str) -> Result<Vec<LetterboxdRow>> {
    let rows = parse_csv_rows(text);
    let header = rows
        .first()
        .ok_or_else(|| crate::error::CoreError::Other("empty CSV file".into()))?;
    let col = |names: &[&str]| {
        header
            .iter()
            .position(|h| names.iter().any(|n| h.trim().eq_ignore_ascii_case(n)))
    };
    let name_i = col(&["Name", "Title"]).ok_or_else(|| {
        crate::error::CoreError::Other("no Name column — is this a Letterboxd CSV export?".into())
    })?;
    let year_i = col(&["Year"]);
    let uri_i = col(&["Letterboxd URI", "URI", "URL"]);
    let mut out = Vec::new();
    for row in rows.iter().skip(1) {
        let name = row
            .get(name_i)
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
        if name.is_empty() {
            continue;
        }
        let year = year_i
            .and_then(|i| row.get(i))
            .and_then(|s| s.trim().parse::<i64>().ok())
            .filter(|y| (1800..=2200).contains(y));
        let uri = uri_i
            .and_then(|i| row.get(i))
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        out.push((name, year, uri));
    }
    Ok(out)
}

/// Import Letterboxd entries (idempotent by name+year) and report how
/// many are already in the library.
pub fn import_letterboxd(conn: &mut Connection, text: &str) -> Result<ImportSummary> {
    let entries = parse_letterboxd_csv(text)?;
    let tx = conn.transaction()?;
    for (name, year, uri) in &entries {
        tx.execute(
            "INSERT INTO imported_watchlist (name, year, uri) VALUES (?1, ?2, ?3) \
             ON CONFLICT(name COLLATE NOCASE, COALESCE(year, 0)) \
             DO UPDATE SET uri = COALESCE(excluded.uri, imported_watchlist.uri)",
            params![name, year, uri],
        )?;
    }
    tx.commit()?;
    let all = list_imported(conn)?;
    let owned = all.iter().filter(|e| e.title_id.is_some()).count();
    Ok(ImportSummary {
        imported: entries.len(),
        owned,
        not_in_library: all.len() - owned,
    })
}

/// Imported entries with live ownership match: title/original/parsed
/// title equal (case-insensitive) and year equal when both known,
/// and the title has an available file.
pub fn list_imported(conn: &Connection) -> Result<Vec<ImportedEntry>> {
    let mut stmt = conn.prepare(
        "SELECT i.id, i.name, i.year, i.uri, t.id, t.poster_path \
         FROM imported_watchlist i \
         LEFT JOIN titles t ON t.id = ( \
           SELECT t2.id FROM titles t2 \
           WHERE (t2.title = i.name COLLATE NOCASE \
                  OR t2.original_title = i.name COLLATE NOCASE \
                  OR t2.parsed_title = i.name COLLATE NOCASE) \
             AND (i.year IS NULL OR t2.year IS NULL OR t2.year = i.year) \
             AND EXISTS (SELECT 1 FROM title_files tf WHERE tf.title_id = t2.id) \
           ORDER BY t2.id LIMIT 1) \
         ORDER BY i.name COLLATE NOCASE, i.year",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(ImportedEntry {
            id: r.get(0)?,
            name: r.get(1)?,
            year: r.get(2)?,
            uri: r.get(3)?,
            title_id: r.get(4)?,
            poster_path: r.get(5)?,
        })
    })?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub fn delete_imported(conn: &Connection, id: i64) -> Result<()> {
    conn.execute("DELETE FROM imported_watchlist WHERE id = ?1", params![id])?;
    Ok(())
}

#[cfg(test)]
mod continue_tests {
    use super::*;
    use crate::db::open_in_memory;

    fn setup() -> Connection {
        let conn = open_in_memory().unwrap();
        add_library(&conn, "/tmp", None).unwrap();
        conn.execute(
            "INSERT INTO titles (kind,title) VALUES ('series','Show')",
            [],
        )
        .unwrap();
        conn
    }
    fn add_ep(conn: &Connection, season: i64, ep: i64, watched: bool, progress: f64, played: i64) {
        conn.execute(
            "INSERT INTO episodes (series_id,season,episode) VALUES (1,?1,?2)",
            params![season, ep],
        )
        .unwrap();
        let eid = conn.last_insert_rowid();
        conn.execute(
            "INSERT INTO files (library_id,location,rel_path,size,modified,episode_id) \
             VALUES (1,?1,?1,1,1,?2)",
            params![format!("/tmp/s{season}e{ep}.mkv"), eid],
        )
        .unwrap();
        let fid = conn.last_insert_rowid();
        conn.execute(
            "INSERT INTO watch_state (file_id,progress_seconds,duration_seconds,is_watched,last_played_at) \
             VALUES (?1,?2,3600,?3,?4)",
            params![fid, progress, watched as i64, played],
        ).unwrap();
    }

    #[test]
    fn next_up_after_finished_episode() {
        let conn = setup();
        add_ep(&conn, 1, 1, true, 0.0, 100);
        add_ep(&conn, 1, 2, false, 0.0, 0);
        // remove watch row for ep2 so it is simply next
        conn.execute("DELETE FROM watch_state WHERE last_played_at=0", [])
            .unwrap();
        let items = continue_watching(&conn).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!((items[0].season, items[0].episode), (Some(1), Some(2)));
    }

    #[test]
    fn mid_episode_is_continue_not_next() {
        let conn = setup();
        add_ep(&conn, 1, 1, false, 600.0, 100);
        add_ep(&conn, 1, 2, false, 0.0, 0);
        conn.execute("DELETE FROM watch_state WHERE last_played_at=0", [])
            .unwrap();
        let items = continue_watching(&conn).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].episode, Some(1));
        assert_eq!(items[0].progress_seconds, 600.0);
    }

    #[test]
    fn finished_series_no_next() {
        let conn = setup();
        add_ep(&conn, 1, 1, true, 0.0, 100);
        assert!(continue_watching(&conn).unwrap().is_empty());
    }

    #[test]
    fn next_up_after_bulk_mark_skips_watched_and_ties() {
        let conn = setup();
        // Bulk mark: S1E1-E3 watched with the SAME last_played_at;
        // E4 already watched earlier, E5 is the real next-up.
        for ep in 1..=3 {
            add_ep(&conn, 1, ep, true, 0.0, 1000);
        }
        add_ep(&conn, 1, 4, true, 0.0, 500);
        add_ep(&conn, 1, 5, false, 0.0, 0);
        conn.execute("DELETE FROM watch_state WHERE last_played_at=0", [])
            .unwrap();
        let items = continue_watching(&conn).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!((items[0].season, items[0].episode), (Some(1), Some(5)));
    }

    #[test]
    fn details_one_row_per_episode_with_two_files() {
        let conn = setup();
        add_ep(&conn, 1, 1, false, 0.0, 0);
        let eid: i64 = conn
            .query_row("SELECT id FROM episodes", [], |r| r.get(0))
            .unwrap();
        conn.execute(
            "INSERT INTO files (library_id,location,rel_path,size,modified,episode_id) \
             VALUES (1,'/tmp/s1e1-4k.mkv','/tmp/s1e1-4k.mkv',2,1,?1)",
            params![eid],
        )
        .unwrap();
        conn.execute("UPDATE episodes SET air_date='2018-06-04'", [])
            .unwrap();
        let d = get_title_details(&conn, 1).unwrap().unwrap();
        assert_eq!(d.episodes.len(), 1);
        assert_eq!(d.episodes[0].air_date.as_deref(), Some("2018-06-04"));
        assert!(d.episodes[0].file_id.is_some());
    }

    #[test]
    fn bulk_mark_writes_no_watch_log() {
        let (mut conn, lib) = list_setup();
        let a = add_movie(&conn, lib, "Bulk A", "matched");
        let b = add_movie(&conn, lib, "Bulk B", "matched");
        let ids: Vec<i64> = [a, b]
            .iter()
            .map(|id| {
                conn.query_row("SELECT id FROM files WHERE title_id=?1", [id], |r| r.get(0))
                    .unwrap()
            })
            .collect();
        set_files_watched(&mut conn, &ids, true).unwrap();
        assert!(list_watch_log(&conn, 10).unwrap().is_empty());
        // Single mark still logs.
        set_file_watched(&conn, ids[0], false).unwrap();
        set_file_watched(&conn, ids[0], true).unwrap();
        assert_eq!(list_watch_log(&conn, 10).unwrap().len(), 1);
    }

    #[test]
    fn unwatch_keeps_old_watch_log_row() {
        let (conn, lib) = list_setup();
        let id = add_movie(&conn, lib, "Old", "matched");
        let fid: i64 = conn
            .query_row("SELECT id FROM files WHERE title_id=?1", [id], |r| r.get(0))
            .unwrap();
        set_file_watched(&conn, fid, true).unwrap();
        conn.execute(
            "UPDATE watch_log SET watched_at = unixepoch() - 3600 WHERE file_id=?1",
            params![fid],
        )
        .unwrap();
        set_file_watched(&conn, fid, false).unwrap();
        assert_eq!(list_watch_log(&conn, 10).unwrap().len(), 1);
    }
    // ---- Phase A: prune / remove_library / list_titles ----

    fn add_movie(conn: &Connection, lib: i64, title: &str, status: &str) -> i64 {
        conn.execute(
            "INSERT INTO titles (kind, title, parsed_title, match_status) \
             VALUES ('movie', ?1, ?1, ?2)",
            params![title, status],
        )
        .unwrap();
        let id = conn.last_insert_rowid();
        conn.execute(
            "INSERT INTO files (library_id, location, rel_path, size, modified, title_id) \
             VALUES (?1, ?2, ?2, 1, 1, ?3)",
            params![lib, format!("/lib/{title}-{id}.mkv"), id],
        )
        .unwrap();
        id
    }

    #[test]
    fn remove_library_prunes_ghosts_keeps_survivors() {
        let mut conn = open_in_memory().unwrap();
        let lib1 = add_library(&conn, "/lib1", None).unwrap();
        let lib2 = add_library(&conn, "/lib2", None).unwrap();
        let gone = add_movie(&conn, lib1, "Gone", "matched");
        let kept = add_movie(&conn, lib2, "Kept", "matched");
        // Series only in lib1.
        conn.execute(
            "INSERT INTO titles (kind, title, parsed_title) VALUES ('series', 'Show', 'Show')",
            [],
        )
        .unwrap();
        let show = conn.last_insert_rowid();
        conn.execute(
            "INSERT INTO episodes (series_id, season, episode) VALUES (?1, 1, 1)",
            [show],
        )
        .unwrap();
        let eid = conn.last_insert_rowid();
        conn.execute(
            "INSERT INTO files (library_id, location, rel_path, size, modified, episode_id) \
             VALUES (?1, '/lib1/s.mkv', 's.mkv', 1, 1, ?2)",
            params![lib1, eid],
        )
        .unwrap();
        set_user_data(&conn, kept, Some(8.0), Some("note"), true).unwrap();
        set_user_data(&conn, gone, Some(5.0), None, false).unwrap();

        remove_library(&mut conn, lib1).unwrap();

        let titles: Vec<String> = {
            let mut st = conn
                .prepare("SELECT title FROM titles ORDER BY id")
                .unwrap();
            st.query_map([], |r| r.get(0))
                .unwrap()
                .collect::<std::result::Result<_, _>>()
                .unwrap()
        };
        assert_eq!(titles, vec!["Kept".to_string()]);
        let eps: i64 = conn
            .query_row("SELECT count(*) FROM episodes", [], |r| r.get(0))
            .unwrap();
        assert_eq!(eps, 0);
        let (rating, favorite): (Option<f64>, i64) = conn
            .query_row(
                "SELECT rating, favorite FROM user_data WHERE title_id = ?1",
                [kept],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!((rating, favorite), (Some(8.0), 1));
    }

    #[test]
    fn prune_keeps_missing_file_titles() {
        let conn = open_in_memory().unwrap();
        let lib = add_library(&conn, "/lib", None).unwrap();
        let id = add_movie(&conn, lib, "Missing", "matched");
        conn.execute("UPDATE files SET missing = 1 WHERE title_id = ?1", [id])
            .unwrap();
        assert_eq!(prune_orphans(&conn).unwrap(), 0);
    }

    fn list_setup() -> (Connection, i64) {
        let conn = open_in_memory().unwrap();
        let lib = add_library(&conn, "/lib", None).unwrap();
        (conn, lib)
    }

    fn names(titles: &[TitleCard]) -> Vec<&str> {
        titles.iter().map(|t| t.title.as_str()).collect()
    }

    #[test]
    fn list_titles_hides_ghosts_and_missing() {
        let (conn, lib) = list_setup();
        add_movie(&conn, lib, "Visible", "matched");
        conn.execute(
            "INSERT INTO titles (kind, title, parsed_title) VALUES ('movie', 'Ghost', 'Ghost')",
            [],
        )
        .unwrap();
        let missing = add_movie(&conn, lib, "MissingOnly", "matched");
        conn.execute(
            "UPDATE files SET missing = 1 WHERE title_id = ?1",
            [missing],
        )
        .unwrap();
        let out = list_titles(&conn, &ListTitlesParams::default()).unwrap();
        assert_eq!(names(&out), vec!["Visible"]);
    }

    #[test]
    fn list_titles_watched_filters() {
        let (conn, lib) = list_setup();
        let never = add_movie(&conn, lib, "NeverPlayed", "matched");
        let done = add_movie(&conn, lib, "Done", "matched");
        let _ = never;
        let fid: i64 = conn
            .query_row("SELECT id FROM files WHERE title_id = ?1", [done], |r| {
                r.get(0)
            })
            .unwrap();
        set_file_watched(&conn, fid, true).unwrap();

        let unwatched = list_titles(
            &conn,
            &ListTitlesParams {
                watched: Some(false),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(names(&unwatched), vec!["NeverPlayed"]);
        let watched = list_titles(
            &conn,
            &ListTitlesParams {
                watched: Some(true),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(names(&watched), vec!["Done"]);
    }

    #[test]
    fn list_titles_unmatched_excludes_manual() {
        let (conn, lib) = list_setup();
        add_movie(&conn, lib, "PendingOne", "pending");
        add_movie(&conn, lib, "NotFoundOne", "not_found");
        add_movie(&conn, lib, "ManualOne", "manual");
        add_movie(&conn, lib, "MatchedOne", "matched");
        let out = list_titles(
            &conn,
            &ListTitlesParams {
                unmatched: Some(true),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(names(&out), vec!["NotFoundOne", "PendingOne"]);
    }

    #[test]
    fn list_titles_search_escaped_and_original_title() {
        let (conn, lib) = list_setup();
        add_movie(&conn, lib, "50% Off", "matched");
        add_movie(&conn, lib, "500 Days", "matched");
        let orig = add_movie(&conn, lib, "English Name", "matched");
        conn.execute(
            "UPDATE titles SET original_title = 'Original Name' WHERE id = ?1",
            [orig],
        )
        .unwrap();
        let pct = list_titles(
            &conn,
            &ListTitlesParams {
                query: Some("50%".into()),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(names(&pct), vec!["50% Off"]);
        let by_orig = list_titles(
            &conn,
            &ListTitlesParams {
                query: Some("Original".into()),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(names(&by_orig), vec!["English Name"]);
    }

    #[test]
    fn list_titles_genre_favorite_year_personal() {
        let (conn, lib) = list_setup();
        let a = add_movie(&conn, lib, "Alpha", "matched");
        let b = add_movie(&conn, lib, "Beta", "matched");
        conn.execute(
            "UPDATE titles SET genres = '[\"Action\",\"Drama\"]', year = 2020 WHERE id = ?1",
            [a],
        )
        .unwrap();
        conn.execute(
            "UPDATE titles SET genres = '[\"Action-Adventure\"]', year = 1999 WHERE id = ?1",
            [b],
        )
        .unwrap();
        set_user_data(&conn, a, Some(9.0), None, true).unwrap();
        set_user_data(&conn, b, Some(4.0), None, false).unwrap();

        let genre = list_titles(
            &conn,
            &ListTitlesParams {
                genre: Some("Action".into()),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(names(&genre), vec!["Alpha"]);
        let fav = list_titles(
            &conn,
            &ListTitlesParams {
                favorite: Some(true),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(names(&fav), vec!["Alpha"]);
        let years = list_titles(
            &conn,
            &ListTitlesParams {
                year_from: Some(2010),
                year_to: Some(2025),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(names(&years), vec!["Alpha"]);
        let personal = list_titles(
            &conn,
            &ListTitlesParams {
                min_personal: Some(8.0),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(names(&personal), vec!["Alpha"]);
    }

    #[test]
    fn list_titles_rating_sort_nulls_last() {
        let (conn, lib) = list_setup();
        let a = add_movie(&conn, lib, "NoRating", "matched");
        let b = add_movie(&conn, lib, "Rated", "matched");
        let _ = a;
        conn.execute("UPDATE titles SET tmdb_rating = 7.5 WHERE id = ?1", [b])
            .unwrap();
        let out = list_titles(
            &conn,
            &ListTitlesParams {
                sort: Some("rating".into()),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(names(&out), vec!["Rated", "NoRating"]);
    }

    #[test]
    fn list_franchises_groups_sorts_and_next_unwatched() {
        let (conn, lib) = list_setup();
        let two = add_movie(&conn, lib, "Saga Two", "matched");
        let one = add_movie(&conn, lib, "Saga One", "matched");
        let solo = add_movie(&conn, lib, "Solo", "matched");
        for (id, year, fid, name) in [
            (two, 2003, 9, "Saga Collection"),
            (one, 2001, 9, "Saga Collection"),
            (solo, 2010, 10, "Solo Collection"),
        ] {
            conn.execute(
                "UPDATE titles SET year = ?1, franchise_id = ?2, franchise_name = ?3 WHERE id = ?4",
                params![year, fid, name, id],
            )
            .unwrap();
        }
        // Mark the first (by year) watched -> next is the sequel.
        let fid: i64 = conn
            .query_row("SELECT id FROM files WHERE title_id = ?1", [one], |r| {
                r.get(0)
            })
            .unwrap();
        conn.execute(
            "INSERT INTO watch_state (file_id, is_watched) VALUES (?1, 1)",
            [fid],
        )
        .unwrap();
        let fr = list_franchises(&conn).unwrap();
        assert_eq!(fr.len(), 1);
        assert_eq!(fr[0].name, "Saga Collection");
        assert_eq!(fr[0].title_ids, vec![one, two]);
        assert_eq!(fr[0].next_title_id, Some(two));
    }

    #[test]
    fn list_genres_distinct_sorted() {
        let (conn, lib) = list_setup();
        let a = add_movie(&conn, lib, "Alpha", "matched");
        let b = add_movie(&conn, lib, "Beta", "matched");
        add_movie(&conn, lib, "NoGenres", "pending");
        conn.execute(
            "UPDATE titles SET genres = '[\"Drama\",\"Action\"]' WHERE id = ?1",
            [a],
        )
        .unwrap();
        conn.execute(
            "UPDATE titles SET genres = '[\"Action\",\"Comedy\"]' WHERE id = ?1",
            [b],
        )
        .unwrap();
        assert_eq!(
            list_genres(&conn).unwrap(),
            vec!["Action", "Comedy", "Drama"]
        );
    }

    #[test]
    fn list_titles_runtime_filter() {
        let (conn, lib) = list_setup();
        for (name, rt) in [
            ("Short", Some(80)),
            ("Mid", Some(100)),
            ("Long", Some(150)),
            ("Unknown", None),
        ] {
            let id = add_movie(&conn, lib, name, "matched");
            conn.execute(
                "UPDATE titles SET runtime_min = ?1 WHERE id = ?2",
                params![rt, id],
            )
            .unwrap();
        }
        let under = list_titles(
            &conn,
            &ListTitlesParams {
                runtime_max: Some(89),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(names(&under), vec!["Short"]);
        let mid = list_titles(
            &conn,
            &ListTitlesParams {
                runtime_min: Some(90),
                runtime_max: Some(119),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(names(&mid), vec!["Mid"]);
        let over = list_titles(
            &conn,
            &ListTitlesParams {
                runtime_min: Some(120),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(names(&over), vec!["Long"]);
    }

    #[test]
    fn home_feed_sections_and_deterministic_film() {
        let (conn, lib) = list_setup();
        let a = add_movie(&conn, lib, "Alpha", "matched");
        let b = add_movie(&conn, lib, "Beta", "matched");
        let c = add_movie(&conn, lib, "Gamma", "pending");
        // a: backdrop+poster, released Dec 15; b: poster only; c: unmatched.
        conn.execute(
            "UPDATE titles SET poster_path='posters/a.jpg', backdrop_path='backdrops/a.jpg', \
             release_date='2020-12-15', imdb_rating=8.5, added_at=100 WHERE id=?1",
            [a],
        )
        .unwrap();
        conn.execute(
            "UPDATE titles SET poster_path='posters/b.jpg', added_at=200 WHERE id=?1",
            [b],
        )
        .unwrap();
        conn.execute("UPDATE titles SET added_at=300 WHERE id=?1", [c])
            .unwrap();
        set_user_data(&conn, b, None, None, true).unwrap();

        let feed = home_feed_on(&conn, "2026-12-15").unwrap();
        // Recent = added_at DESC, slim cards carry imdb rating.
        assert_eq!(names(&feed.recent_movies), vec!["Gamma", "Beta", "Alpha"]);
        assert_eq!(feed.recent_movies[2].imdb_rating, Some(8.5));
        assert!(feed.recent_series.is_empty());
        assert_eq!(names(&feed.favorites), vec!["Beta"]);
        // Mosaic prefers backdrop holders, then newest.
        assert_eq!(names(&feed.mosaic), vec!["Alpha", "Gamma", "Beta"]);
        // Hero: matched + backdrop only.
        assert_eq!(names(&feed.hero), vec!["Alpha"]);
        assert_eq!(names(&feed.on_this_day), vec!["Alpha"]);
        // Film of the day: deterministic for a date, from matched+poster pool.
        let again = home_feed_on(&conn, "2026-12-15").unwrap();
        assert_eq!(
            feed.film_of_day.as_ref().map(|t| t.id),
            again.film_of_day.as_ref().map(|t| t.id)
        );
        assert!(matches!(feed.film_of_day.as_ref().map(|t| t.id), Some(x) if x == a || x == b));
    }

    #[test]
    fn hidden_titles_excluded_and_restored() {
        let (conn, lib) = list_setup();
        let junk = add_movie(&conn, lib, "Bro Code", "not_found");
        add_movie(&conn, lib, "Dune", "matched");
        set_title_hidden(&conn, junk, true).unwrap();
        let list = list_titles(&conn, &ListTitlesParams::default()).unwrap();
        assert_eq!(names(&list), vec!["Dune"]);
        let feed = home_feed_on(&conn, "2026-12-15").unwrap();
        assert_eq!(names(&feed.recent_movies), vec!["Dune"]);
        assert!(feed.mosaic.iter().all(|t| t.id != junk));
        let all = list_titles(
            &conn,
            &ListTitlesParams {
                include_hidden: true,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(all.len(), 2);
        assert_eq!(names(&list_hidden_titles(&conn).unwrap()), vec!["Bro Code"]);
        set_title_hidden(&conn, junk, false).unwrap();
        assert_eq!(
            list_titles(&conn, &ListTitlesParams::default())
                .unwrap()
                .len(),
            2
        );
        assert!(list_hidden_titles(&conn).unwrap().is_empty());
    }

    #[test]
    fn repair_missing_years_and_rematch_once() {
        let (conn, lib) = list_setup();
        let a = add_movie(&conn, lib, "Alien Earth", "matched");
        conn.execute(
            "UPDATE titles SET release_date='2025-08-12' WHERE id=?1",
            [a],
        )
        .unwrap();
        let b = add_movie(&conn, lib, "No Dates", "matched");
        let c = add_movie(&conn, lib, "Clarksons Farm", "not_found");
        assert_eq!(repair_missing_years(&conn).unwrap(), (1, 1));
        let year: Option<i64> = conn
            .query_row("SELECT year FROM titles WHERE id=?1", [a], |r| r.get(0))
            .unwrap();
        assert_eq!(year, Some(2025));
        assert_eq!(repair_missing_years(&conn).unwrap(), (0, 1));
        let _ = b;
        assert_eq!(rematch_v2_once(&conn).unwrap(), 1);
        let status: String = conn
            .query_row("SELECT match_status FROM titles WHERE id=?1", [c], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(status, "pending");
        // Second run is a no-op even if it fails again.
        conn.execute(
            "UPDATE titles SET match_status='not_found' WHERE id=?1",
            [c],
        )
        .unwrap();
        assert_eq!(rematch_v2_once(&conn).unwrap(), 0);
    }

    #[test]
    fn recap_stats_aggregates() {
        let (conn, lib) = list_setup();
        let a = add_movie(&conn, lib, "Alpha", "matched");
        let b = add_movie(&conn, lib, "Beta", "matched");
        conn.execute(
            "UPDATE titles SET runtime_min=120, genres='[\"Drama\",\"Crime\"]' WHERE id=?1",
            [a],
        )
        .unwrap();
        conn.execute(
            "UPDATE titles SET runtime_min=60, genres='[\"Drama\"]' WHERE id=?1",
            [b],
        )
        .unwrap();
        set_user_data(&conn, a, Some(10.0), None, true).unwrap();
        set_user_data(&conn, b, Some(6.0), None, false).unwrap();
        for id in [a, b] {
            let fid: i64 = conn
                .query_row("SELECT id FROM files WHERE title_id=?1", [id], |r| r.get(0))
                .unwrap();
            set_file_watched(&conn, fid, true).unwrap();
        }
        let s = recap_stats(&conn).unwrap();
        assert_eq!(
            (s.total, s.movies, s.minutes, s.distinct_titles),
            (2, 2, 180, 2)
        );
        assert_eq!(s.avg_rating, Some(8.0));
        assert_eq!(s.favorites, 1);
        assert_eq!(s.genres[0].genre, "Drama");
        assert_eq!(s.genres[0].count, 2);
        assert_eq!(s.histogram, vec![0, 0, 1, 0, 1]);
        assert_eq!(s.days.iter().map(|d| d.count).sum::<i64>(), 2);
    }
    #[test]
    fn watch_log_inserted_once_on_mark() {
        let (conn, lib) = list_setup();
        let done = add_movie(&conn, lib, "Done", "matched");
        let fid: i64 = conn
            .query_row("SELECT id FROM files WHERE title_id=?1", [done], |r| {
                r.get(0)
            })
            .unwrap();
        set_file_watched(&conn, fid, true).unwrap();
        set_file_watched(&conn, fid, true).unwrap();
        let log = list_watch_log(&conn, 10).unwrap();
        assert_eq!(log.len(), 1);
        assert_eq!(log[0].title, "Done");
        let lp: Option<i64> = conn
            .query_row(
                "SELECT last_played_at FROM watch_state WHERE file_id=?1",
                [fid],
                |r| r.get(0),
            )
            .unwrap();
        assert!(lp.is_some());
        // Accidental toggle: unwatch drops the fresh diary row,
        // re-marking creates exactly one again.
        set_file_watched(&conn, fid, false).unwrap();
        assert_eq!(list_watch_log(&conn, 10).unwrap().len(), 0);
        set_file_watched(&conn, fid, true).unwrap();
        assert_eq!(list_watch_log(&conn, 10).unwrap().len(), 1);
    }
    // ---- G7: watchlist + Letterboxd import ----

    #[test]
    fn watchlist_toggle_keeps_user_data() {
        let (conn, lib) = list_setup();
        let id = add_movie(&conn, lib, "Dune", "matched");
        set_user_data(&conn, id, Some(9.0), Some("great"), true).unwrap();
        set_watchlist(&conn, id, true).unwrap();
        let wl = list_watchlist(&conn).unwrap();
        assert_eq!(names(&wl), vec!["Dune"]);
        let d = get_title_details(&conn, id).unwrap().unwrap();
        assert!(d.watchlist && d.favorite && d.rating == Some(9.0));
        // Saving rating/favorite must not clear the watchlist flag.
        set_user_data(&conn, id, Some(8.0), None, false).unwrap();
        assert!(get_title_details(&conn, id).unwrap().unwrap().watchlist);
        set_watchlist(&conn, id, false).unwrap();
        assert!(list_watchlist(&conn).unwrap().is_empty());
        // Toggle with no prior user_data row.
        let id2 = add_movie(&conn, lib, "Arrival", "matched");
        set_watchlist(&conn, id2, true).unwrap();
        assert_eq!(names(&list_watchlist(&conn).unwrap()), vec!["Arrival"]);
    }

    #[test]
    fn letterboxd_csv_parse_quoted_and_reordered() {
        let csv = "Letterboxd URI,Year,Name,Date\r\n\
                   https://boxd.it/2a9k,2021,\"Dune: Part, One\",2024-01-01\r\n\
                   https://boxd.it/xyz,,\"Quote \"\"Film\"\"\",2024-01-02\r\n\
                   ,1999,,\r\n";
        let rows = parse_letterboxd_csv(csv).unwrap();
        assert_eq!(
            rows,
            vec![
                (
                    "Dune: Part, One".to_string(),
                    Some(2021),
                    Some("https://boxd.it/2a9k".to_string())
                ),
                (
                    "Quote \"Film\"".to_string(),
                    None,
                    Some("https://boxd.it/xyz".to_string())
                ),
            ]
        );
        assert!(parse_letterboxd_csv("Foo,Bar\n1,2\n").is_err());
        assert!(parse_letterboxd_csv("").is_err());
    }

    #[test]
    fn letterboxd_import_matches_owned_by_title_year() {
        let (mut conn, lib) = list_setup();
        let dune = add_movie(&conn, lib, "Dune", "matched");
        conn.execute("UPDATE titles SET year = 2021 WHERE id = ?1", [dune])
            .unwrap();
        // Same title, wrong year in library only -> not owned.
        let csv = "Date,Name,Year,Letterboxd URI\n\
                   2024-01-01,Dune,2021,https://boxd.it/a\n\
                   2024-01-01,Dune,1984,https://boxd.it/b\n\
                   2024-01-01,Not Owned,2000,https://boxd.it/c\n";
        let s = import_letterboxd(&mut conn, csv).unwrap();
        assert_eq!(
            s,
            ImportSummary {
                imported: 3,
                owned: 1,
                not_in_library: 2
            }
        );
        // Re-import is idempotent.
        let s2 = import_letterboxd(&mut conn, csv).unwrap();
        assert_eq!(s2.imported, 3);
        assert_eq!(list_imported(&conn).unwrap().len(), 3);
        let owned: Vec<_> = list_imported(&conn)
            .unwrap()
            .into_iter()
            .filter(|e| e.title_id.is_some())
            .collect();
        assert_eq!(owned[0].title_id, Some(dune));
        delete_imported(&conn, owned[0].id).unwrap();
        assert_eq!(list_imported(&conn).unwrap().len(), 2);
    }
}
