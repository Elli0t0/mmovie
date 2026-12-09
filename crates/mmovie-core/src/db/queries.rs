use super::models::Library;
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
             match_status, added_at FROM titles WHERE id = ?1",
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

pub fn set_file_watched(conn: &Connection, file_id: i64, watched: bool) -> Result<()> {
    conn.execute(
        "INSERT INTO watch_state (file_id, is_watched, progress_seconds) VALUES (?1,?2,0) \
         ON CONFLICT(file_id) DO UPDATE SET is_watched=excluded.is_watched, \
         progress_seconds = CASE WHEN excluded.is_watched=1 THEN 0 ELSE progress_seconds END",
        params![file_id, watched as i64],
    )?;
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
