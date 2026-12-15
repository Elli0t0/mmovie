pub mod models;
pub mod queries;

use crate::error::Result;
use crate::parser::{parse_relative_path, Parsed};
use rusqlite::{params, Connection};
use rusqlite_migration::{Migrations, M};
use std::path::Path;

const MIGRATIONS_SLICE: &[M<'_>] = &[
    M::up(include_str!("../../migrations/0001_init.sql")),
    M::up(include_str!("../../migrations/0002_parsed_title.sql")),
    M::up(include_str!("../../migrations/0003_release_date.sql")),
    M::up(include_str!("../../migrations/0004_franchise.sql")),
    M::up(include_str!("../../migrations/0005_watch_log.sql")),
    M::up(include_str!("../../migrations/0006_ambient_rgb.sql")),
    M::up(include_str!("../../migrations/0007_watchlist.sql")),
    M::up(include_str!("../../migrations/0008_imdb.sql")),
    M::up(include_str!("../../migrations/0009_titles_added_index.sql")),
    M::up(include_str!("../../migrations/0010_hidden.sql")),
];
const MIGRATIONS: Migrations<'_> = Migrations::from_slice(MIGRATIONS_SLICE);

fn prepare(conn: &mut Connection) -> Result<()> {
    conn.pragma_update(None, "journal_mode", "WAL")?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    MIGRATIONS.to_latest(conn)?;
    backfill_parsed_titles(conn)?;
    queries::prune_orphans(conn)?;
    Ok(())
}

/// Fill `parsed_title` for rows created before migration 0002 (or any
/// other NULL): parse the first linked file's rel_path, else the title.
fn backfill_parsed_titles(conn: &Connection) -> Result<()> {
    let rows: Vec<(i64, String, Option<String>)> = {
        let mut stmt = conn.prepare(
            "SELECT t.id, t.title, \
                    (SELECT f.rel_path FROM files f \
                      LEFT JOIN episodes e ON e.id = f.episode_id \
                      WHERE f.title_id = t.id OR e.series_id = t.id \
                      ORDER BY f.id LIMIT 1) \
             FROM titles t WHERE t.parsed_title IS NULL",
        )?;
        let mapped = stmt.query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Option<String>>(2)?,
            ))
        })?;
        let mut v = Vec::new();
        for r in mapped {
            v.push(r?);
        }
        v
    };
    for (id, title, rel_path) in rows {
        let parsed = match rel_path.as_deref().map(parse_relative_path) {
            Some(Parsed::Movie { title, .. }) => title,
            Some(Parsed::Episode { series_title, .. }) => series_title,
            None => title,
        };
        conn.execute(
            "UPDATE titles SET parsed_title = ?1 WHERE id = ?2",
            params![parsed, id],
        )?;
    }
    Ok(())
}

/// Open (creating if needed) the database at `path` and run migrations.
pub fn open(path: &Path) -> Result<Connection> {
    let mut conn = Connection::open(path)?;
    prepare(&mut conn)?;
    Ok(conn)
}

/// In-memory database with migrations applied (tests).
pub fn open_in_memory() -> Result<Connection> {
    let mut conn = Connection::open_in_memory()?;
    prepare(&mut conn)?;
    Ok(conn)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrations_validate() {
        assert!(MIGRATIONS.validate().is_ok());
    }

    #[test]
    fn open_in_memory_has_tables() {
        let conn = open_in_memory().unwrap();
        let n: i64 = conn
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE type='table' AND name IN \
                 ('libraries','titles','episodes','files','watch_state','user_data',\
                  'collections','collection_items','settings')",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(n, 9);
    }
    #[test]
    fn migration_0002_backfills_parsed_title_and_prunes() {
        let mut conn = Connection::open_in_memory().unwrap();
        conn.pragma_update(None, "foreign_keys", "ON").unwrap();
        let m1 = Migrations::from_slice(&MIGRATIONS_SLICE[..1]);
        m1.to_latest(&mut conn).unwrap();
        conn.execute(
            "INSERT INTO libraries (id, location) VALUES (1, '/lib')",
            [],
        )
        .unwrap();
        // Matched movie whose title was renamed by TMDB.
        conn.execute(
            "INSERT INTO titles (id, kind, title, year, match_status) \
             VALUES (1, 'movie', 'Marvel''s Jessica Jones', 2015, 'matched')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO files (library_id, location, rel_path, size, modified, title_id) \
             VALUES (1, '/lib/Jessica Jones (2015).mkv', 'Jessica Jones (2015).mkv', 1, 1, 1)",
            [],
        )
        .unwrap();
        // Series via episode file.
        conn.execute(
            "INSERT INTO titles (id, kind, title) VALUES (2, 'series', 'INVINCIBLE')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO episodes (id, series_id, season, episode) VALUES (1, 2, 1, 1)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO files (library_id, location, rel_path, size, modified, episode_id) \
             VALUES (1, '/lib/Invincible/S01E01.mkv', 'Invincible/S01E01.mkv', 1, 1, 1)",
            [],
        )
        .unwrap();
        // Ghost title with no file: pruned by prepare().
        conn.execute(
            "INSERT INTO titles (id, kind, title) VALUES (3, 'movie', 'Ghost')",
            [],
        )
        .unwrap();

        prepare(&mut conn).unwrap();

        let parsed: Vec<(i64, Option<String>)> = {
            let mut stmt = conn
                .prepare("SELECT id, parsed_title FROM titles ORDER BY id")
                .unwrap();
            stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
                .unwrap()
                .collect::<std::result::Result<_, _>>()
                .unwrap()
        };
        assert_eq!(
            parsed,
            vec![
                (1, Some("Jessica Jones".to_string())),
                (2, Some("Invincible".to_string())),
            ]
        );
        // title_files view exists and sees both files.
        let n: i64 = conn
            .query_row("SELECT count(*) FROM title_files", [], |r| r.get(0))
            .unwrap();
        assert_eq!(n, 2);
    }
    #[test]
    fn migration_0003_adds_release_date() {
        let mut conn = Connection::open_in_memory().unwrap();
        Migrations::from_slice(&MIGRATIONS_SLICE[..2])
            .to_latest(&mut conn)
            .unwrap();
        conn.execute(
            "INSERT INTO libraries (id, location) VALUES (1, '/lib')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO titles (id, kind, title, parsed_title) VALUES (1, 'movie', 'Dune', 'Dune')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO files (library_id, location, rel_path, size, modified, title_id) \
             VALUES (1, '/lib/Dune.mkv', 'Dune.mkv', 1, 1, 1)",
            [],
        )
        .unwrap();
        prepare(&mut conn).unwrap();
        conn.execute(
            "UPDATE titles SET release_date = '2021-10-22' WHERE id = 1",
            [],
        )
        .unwrap();
        let rd: Option<String> = conn
            .query_row("SELECT release_date FROM titles WHERE id = 1", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(rd.as_deref(), Some("2021-10-22"));
    }
}
