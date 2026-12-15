//! Seed fake titles for scroll-perf testing (Phase 1 gate).
//! Usage: cargo run -p mmovie-core --example seed_fake_library -- <db-path> [count]
//! WARNING: writes into the given DB. Back it up first; use a copy for
//! perf runs. Reuses existing poster/backdrop paths cyclically when the
//! DB already has matched titles, so decode cost is realistic.
use mmovie_core::db::{open, queries::add_library};
use rusqlite::params;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db_path = std::env::args()
        .nth(1)
        .ok_or("usage: seed_fake_library <db-path> [count]")?;
    let count: usize = std::env::args()
        .nth(2)
        .map(|s| s.parse())
        .transpose()?
        .unwrap_or(3000);
    let mut conn = open(std::path::Path::new(&db_path))?;
    let lib = add_library(&conn, "/fake-perf-library", Some("Perf seed"))?;
    let posters: Vec<(Option<String>, Option<String>)> = {
        let mut stmt = conn.prepare(
            "SELECT poster_path, backdrop_path FROM titles \
             WHERE poster_path IS NOT NULL LIMIT 200",
        )?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
        rows.collect::<std::result::Result<_, _>>()?
    };
    let tx = conn.transaction()?;
    for i in 0..count {
        let (poster, backdrop) = if posters.is_empty() {
            (None, None)
        } else {
            posters[i % posters.len()].clone()
        };
        let kind = if i % 3 == 0 { "series" } else { "movie" };
        tx.execute(
            "INSERT INTO titles (kind, title, parsed_title, year, runtime_min, \
             tmdb_rating, poster_path, backdrop_path, match_status, added_at) \
             VALUES (?1, ?2, ?2, ?3, 110, 7.5, ?4, ?5, 'matched', unixepoch() - ?6)",
            params![
                kind,
                format!("Fake Title {i:05}"),
                1980 + (i % 45) as i64,
                poster,
                backdrop,
                (count - i) as i64
            ],
        )?;
        let id = tx.last_insert_rowid();
        if kind == "series" {
            tx.execute(
                "INSERT INTO episodes (series_id, season, episode) VALUES (?1, 1, 1)",
                [id],
            )?;
            let eid = tx.last_insert_rowid();
            tx.execute(
                "INSERT INTO files (library_id, location, rel_path, size, modified, episode_id) \
                 VALUES (?1, ?2, ?2, 1, 1, ?3)",
                params![lib, format!("/fake-perf-library/fake-{i}.mkv"), eid],
            )?;
        } else {
            tx.execute(
                "INSERT INTO files (library_id, location, rel_path, size, modified, title_id) \
                 VALUES (?1, ?2, ?2, 1, 1, ?3)",
                params![lib, format!("/fake-perf-library/fake-{i}.mkv"), id],
            )?;
        }
    }
    tx.commit()?;
    println!("seeded {count} fake titles into {db_path} (library {lib})");
    Ok(())
}
