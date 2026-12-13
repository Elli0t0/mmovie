//! Background metadata job: match pending titles against TMDB, fill
//! details/episodes, cache images. Safe to run while the UI is usable;
//! the DB lock is only held for short queries, never across network I/O.

use crate::error::Result;
use crate::images::ImageCache;
use crate::tmdb::{matcher::pick_best, Tmdb};
use rusqlite::{params, Connection};
use std::sync::{Arc, Mutex};

struct Pending {
    id: i64,
    kind: String,
    title: String,
    year: Option<u16>,
}

fn pending_titles(conn: &Connection) -> Result<Vec<Pending>> {
    let mut stmt = conn.prepare(
        "SELECT id, kind, title, year FROM titles WHERE match_status = 'pending' ORDER BY id",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(Pending {
            id: r.get(0)?,
            kind: r.get(1)?,
            title: r.get(2)?,
            year: r.get::<_, Option<i64>>(3)?.map(|y| y as u16),
        })
    })?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

fn cast_json(cast: &[crate::tmdb::models::CastMember]) -> String {
    let items: Vec<serde_json::Value> = cast
        .iter()
        .take(20)
        .map(|c| {
            serde_json::json!({
                "name": c.name,
                "character": c.character,
                "profile_path": c.profile_path,
            })
        })
        .collect();
    serde_json::Value::Array(items).to_string()
}

/// Enrich all pending titles. `on_progress(done, total)` after each title.
/// Returns how many titles were matched.
pub async fn enrich_pending(
    db: &Arc<Mutex<Connection>>,
    tmdb: &Tmdb,
    images: &ImageCache,
    mut on_progress: impl FnMut(usize, usize) + Send,
) -> Result<usize> {
    let pending = {
        let conn = db.lock().unwrap_or_else(|e| e.into_inner());
        pending_titles(&conn)?
    };
    let total = pending.len();
    let mut matched = 0;

    for (i, p) in pending.iter().enumerate() {
        let hits = if p.kind == "series" {
            tmdb.search_tv(&p.title.replace('-', " "), p.year).await
        } else {
            tmdb.search_movie(&p.title.replace('-', " "), p.year).await
        };
        let hit = match hits {
            Ok(h) => pick_best(&h, &p.title, p.year).cloned(),
            Err(_) => None,
        };
        let Some(hit) = hit else {
            let conn = db.lock().unwrap_or_else(|e| e.into_inner());
            conn.execute(
                "UPDATE titles SET match_status = 'not_found' WHERE id = ?1",
                params![p.id],
            )?;
            on_progress(i + 1, total);
            continue;
        };

        if p.kind == "series" {
            if let Ok(d) = tmdb.tv_details(hit.id).await {
                let poster = match &d.poster_path {
                    Some(path) => images
                        .ensure(tmdb.http(), "posters", path)
                        .await
                        .ok()
                        .flatten(),
                    None => None,
                };
                let backdrop = match &d.backdrop_path {
                    Some(path) => images
                        .ensure(tmdb.http(), "backdrops", path)
                        .await
                        .ok()
                        .flatten(),
                    None => None,
                };
                let seasons: Vec<i64> = {
                    let conn = db.lock().unwrap_or_else(|e| e.into_inner());
                    let mut stmt =
                        conn.prepare("SELECT DISTINCT season FROM episodes WHERE series_id = ?1")?;
                    let rows = stmt.query_map(params![p.id], |r| r.get(0))?;
                    let mut v = Vec::new();
                    for r in rows {
                        v.push(r?);
                    }
                    v
                };
                for season in seasons {
                    if let Ok(sd) = tmdb.season_details(hit.id, season).await {
                        let conn = db.lock().unwrap_or_else(|e| e.into_inner());
                        for ep in &sd.episodes {
                            conn.execute(
                                "UPDATE episodes SET name = ?1, overview = ?2, \
                                 still_path = ?3, runtime_min = ?4, air_date = ?5 \
                                 WHERE series_id = ?6 AND season = ?7 AND episode = ?8",
                                params![
                                    ep.name,
                                    ep.overview,
                                    ep.still_path,
                                    ep.runtime,
                                    ep.air_date,
                                    p.id,
                                    season,
                                    ep.episode_number
                                ],
                            )
                            .ok();
                        }
                    }
                }
                let genres: Vec<&str> = d.genres.iter().map(|g| g.name.as_str()).collect();
                let conn = db.lock().unwrap_or_else(|e| e.into_inner());
                conn.execute(
                    "UPDATE titles SET tmdb_id = ?1, title = ?2, original_title = ?3, \
                     overview = ?4, tagline = ?5, runtime_min = ?6, genres = ?7, \
                     cast_json = ?8, tmdb_rating = ?9, poster_path = ?10, \
                     backdrop_path = ?11, match_status = 'matched' WHERE id = ?12",
                    params![
                        d.id,
                        d.name,
                        d.original_name,
                        d.overview,
                        d.tagline,
                        d.episode_run_time.first(),
                        serde_json::to_string(&genres).unwrap_or_default(),
                        cast_json(&d.credits.cast),
                        d.vote_average,
                        poster,
                        backdrop,
                        p.id
                    ],
                )
                .ok();
                matched += 1;
            }
        } else if let Ok(d) = tmdb.movie_details(hit.id).await {
            let poster = match &d.poster_path {
                Some(path) => images
                    .ensure(tmdb.http(), "posters", path)
                    .await
                    .ok()
                    .flatten(),
                None => None,
            };
            let backdrop = match &d.backdrop_path {
                Some(path) => images
                    .ensure(tmdb.http(), "backdrops", path)
                    .await
                    .ok()
                    .flatten(),
                None => None,
            };
            let genres: Vec<&str> = d.genres.iter().map(|g| g.name.as_str()).collect();
            let conn = db.lock().unwrap_or_else(|e| e.into_inner());
            conn.execute(
                "UPDATE titles SET tmdb_id = ?1, title = ?2, original_title = ?3, \
                 overview = ?4, tagline = ?5, runtime_min = ?6, genres = ?7, \
                 cast_json = ?8, tmdb_rating = ?9, poster_path = ?10, \
                 backdrop_path = ?11, match_status = 'matched' WHERE id = ?12",
                params![
                    d.id,
                    d.title,
                    d.original_title,
                    d.overview,
                    d.tagline,
                    d.runtime,
                    serde_json::to_string(&genres).unwrap_or_default(),
                    cast_json(&d.credits.cast),
                    d.vote_average,
                    poster,
                    backdrop,
                    p.id
                ],
            )
            .ok();
            matched += 1;
        }
        on_progress(i + 1, total);
    }
    Ok(matched)
}

/// Apply a user-chosen TMDB match ("Fix match" dialog).
pub async fn apply_manual_match(
    db: &Arc<Mutex<Connection>>,
    tmdb: &Tmdb,
    images: &ImageCache,
    title_id: i64,
    tmdb_id: i64,
) -> Result<()> {
    let kind: String = {
        let conn = db.lock().unwrap_or_else(|e| e.into_inner());
        conn.query_row(
            "SELECT kind FROM titles WHERE id = ?1",
            params![title_id],
            |r| r.get(0),
        )?
    };
    if kind == "series" {
        let d = tmdb.tv_details(tmdb_id).await?;
        let poster = match &d.poster_path {
            Some(p) => images
                .ensure(tmdb.http(), "posters", p)
                .await
                .ok()
                .flatten(),
            None => None,
        };
        let backdrop = match &d.backdrop_path {
            Some(p) => images
                .ensure(tmdb.http(), "backdrops", p)
                .await
                .ok()
                .flatten(),
            None => None,
        };
        let genres: Vec<&str> = d.genres.iter().map(|g| g.name.as_str()).collect();
        let conn = db.lock().unwrap_or_else(|e| e.into_inner());
        conn.execute(
            "UPDATE titles SET tmdb_id=?1, title=?2, original_title=?3, overview=?4, \
             tagline=?5, runtime_min=?6, genres=?7, cast_json=?8, tmdb_rating=?9, \
             poster_path=?10, backdrop_path=?11, match_status='manual' WHERE id=?12",
            params![
                d.id,
                d.name,
                d.original_name,
                d.overview,
                d.tagline,
                d.episode_run_time.first(),
                serde_json::to_string(&genres).unwrap_or_default(),
                cast_json(&d.credits.cast),
                d.vote_average,
                poster,
                backdrop,
                title_id
            ],
        )?;
    } else {
        let d = tmdb.movie_details(tmdb_id).await?;
        let poster = match &d.poster_path {
            Some(p) => images
                .ensure(tmdb.http(), "posters", p)
                .await
                .ok()
                .flatten(),
            None => None,
        };
        let backdrop = match &d.backdrop_path {
            Some(p) => images
                .ensure(tmdb.http(), "backdrops", p)
                .await
                .ok()
                .flatten(),
            None => None,
        };
        let genres: Vec<&str> = d.genres.iter().map(|g| g.name.as_str()).collect();
        let conn = db.lock().unwrap_or_else(|e| e.into_inner());
        conn.execute(
            "UPDATE titles SET tmdb_id=?1, title=?2, original_title=?3, overview=?4, \
             tagline=?5, runtime_min=?6, genres=?7, cast_json=?8, tmdb_rating=?9, \
             poster_path=?10, backdrop_path=?11, match_status='manual' WHERE id=?12",
            params![
                d.id,
                d.title,
                d.original_title,
                d.overview,
                d.tagline,
                d.runtime,
                serde_json::to_string(&genres).unwrap_or_default(),
                cast_json(&d.credits.cast),
                d.vote_average,
                poster,
                backdrop,
                title_id
            ],
        )?;
    }
    Ok(())
}
