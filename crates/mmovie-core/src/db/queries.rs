use super::models::{Franchise, Library, Title};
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
    pub collection_ids: Vec<i64>,
}

pub fn get_title_details(conn: &Connection, title_id: i64) -> Result<Option<TitleDetails>> {
    let title = conn
        .query_row(
            "SELECT id, kind, title, original_title, year, tmdb_id, overview, tagline, \
             runtime_min, genres, cast_json, tmdb_rating, poster_path, backdrop_path, \
             match_status, added_at, release_date, franchise_id, franchise_name, ambient_rgb FROM titles WHERE id = ?1",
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
             COALESCE(w.duration_seconds,0), COALESCE(w.is_watched,0) \
             FROM episodes e LEFT JOIN files f ON f.episode_id = e.id AND f.missing = 0 \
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

    let (rating, notes, favorite) = conn
        .query_row(
            "SELECT rating, notes, favorite FROM user_data WHERE title_id = ?1",
            params![title_id],
            |r| {
                Ok((
                    r.get::<_, Option<f64>>(0)?,
                    r.get::<_, Option<String>>(1)?,
                    r.get::<_, i64>(2)? != 0,
                ))
            },
        )
        .optional()?
        .unwrap_or((None, None, false));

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

pub fn set_file_watched(conn: &Connection, file_id: i64, watched: bool) -> Result<()> {
    let already = watched && was_watched(conn, file_id);
    conn.execute(
        "INSERT INTO watch_state (file_id, is_watched, progress_seconds, last_played_at) \
         VALUES (?1,?2,0,unixepoch()) \
         ON CONFLICT(file_id) DO UPDATE SET is_watched=excluded.is_watched, \
         last_played_at = unixepoch(), \
         progress_seconds = CASE WHEN excluded.is_watched=1 THEN 0 ELSE progress_seconds END",
        params![file_id, watched as i64],
    )?;
    if watched && !already {
        log_watch(conn, file_id)?;
    }
    Ok(())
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

pub fn set_files_watched(conn: &mut Connection, file_ids: &[i64], watched: bool) -> Result<()> {
    let tx = conn.transaction()?;
    for id in file_ids {
        set_file_watched(&tx, *id, watched)?;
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
                                         ORDER BY w.last_played_at DESC) AS rn \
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
               WHERE l.rn = 1 AND l.is_watched = 1 \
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
}

pub fn list_titles(conn: &Connection, p: &ListTitlesParams) -> Result<Vec<Title>> {
    let order = match p.sort.as_deref() {
        Some("year") => "t.year IS NULL, t.year DESC, t.title COLLATE NOCASE, t.id",
        Some("added") => "t.added_at DESC, t.id DESC",
        Some("rating") => "t.tmdb_rating IS NULL, t.tmdb_rating DESC, t.id",
        Some("personal") => "ud.rating IS NULL, ud.rating DESC, t.id",
        _ => "t.title COLLATE NOCASE, t.id",
    };
    let sql = format!(
        "SELECT t.id, t.kind, t.title, t.original_title, t.year, t.tmdb_id, t.overview, t.tagline, \
         t.runtime_min, t.genres, t.cast_json, t.tmdb_rating, t.poster_path, t.backdrop_path, \
         t.match_status, t.added_at, t.release_date, t.franchise_id, t.franchise_name, t.ambient_rgb FROM titles t \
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
                release_date: r.get(16)?,
                franchise_id: r.get(17)?,
                franchise_name: r.get(18)?,
                ambient_rgb: r.get(19)?,
            })
        },
    )?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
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

    fn names(titles: &[Title]) -> Vec<&str> {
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
        set_file_watched(&conn, fid, false).unwrap();
        set_file_watched(&conn, fid, true).unwrap();
        assert_eq!(list_watch_log(&conn, 10).unwrap().len(), 2);
    }
}
