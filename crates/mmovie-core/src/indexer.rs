use crate::error::Result;
use crate::parser::{parse_relative_path, Parsed};
use crate::scanner::RawFile;
use rusqlite::{params, Connection, OptionalExtension};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub struct IndexStats {
    pub added: usize,
    pub updated: usize,
    pub unchanged: usize,
    pub missing: usize,
}

fn upsert_title(conn: &Connection, kind: &str, title: &str, year: Option<u16>) -> Result<i64> {
    let existing: Option<i64> = conn
        .query_row(
            "SELECT id FROM titles WHERE kind = ?1 AND lower(title) = lower(?2) \
             AND year IS ?3 ORDER BY id LIMIT 1",
            params![kind, title, year.map(|y| y as i64)],
            |r| r.get(0),
        )
        .optional()?;
    if let Some(id) = existing {
        return Ok(id);
    }
    conn.execute(
        "INSERT INTO titles (kind, title, year) VALUES (?1, ?2, ?3)",
        params![kind, title, year.map(|y| y as i64)],
    )?;
    Ok(conn.last_insert_rowid())
}

fn upsert_episode(conn: &Connection, series_id: i64, season: u32, episode: u32) -> Result<i64> {
    conn.execute(
        "INSERT OR IGNORE INTO episodes (series_id, season, episode) VALUES (?1, ?2, ?3)",
        params![series_id, season as i64, episode as i64],
    )?;
    let id = conn.query_row(
        "SELECT id FROM episodes WHERE series_id = ?1 AND season = ?2 AND episode = ?3",
        params![series_id, season as i64, episode as i64],
        |r| r.get(0),
    )?;
    Ok(id)
}

/// Link a parsed file to its title/episode rows, creating them as pending.
fn link(conn: &Connection, rel_path: &str) -> Result<(Option<i64>, Option<i64>)> {
    match parse_relative_path(rel_path) {
        Parsed::Movie { title, year } => {
            Ok((Some(upsert_title(conn, "movie", &title, year)?), None))
        }
        Parsed::Episode {
            series_title,
            year,
            season,
            episode,
        } => {
            let series_id = upsert_title(conn, "series", &series_title, year)?;
            Ok((
                None,
                Some(upsert_episode(conn, series_id, season, episode)?),
            ))
        }
    }
}

/// Index one library scan in a single transaction. Incremental: unchanged
/// files (same location, size, modified) are skipped; files that vanished
/// from the scan are marked `missing = 1` (rows are kept).
pub fn index_files(
    conn: &mut Connection,
    library_id: i64,
    files: &[RawFile],
) -> Result<IndexStats> {
    let tx = conn.transaction()?;
    let mut stats = IndexStats::default();

    let mut existing: HashMap<String, (i64, i64, i64, bool)> = HashMap::new();
    {
        let mut stmt = tx.prepare(
            "SELECT location, id, size, modified, missing FROM files WHERE library_id = ?1",
        )?;
        let rows = stmt.query_map(params![library_id], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, i64>(4)? != 0,
            ))
        })?;
        for row in rows {
            let (loc, id, size, modified, missing) = row?;
            existing.insert(loc, (id, size, modified, missing));
        }
    }

    let seen: HashSet<&str> = files.iter().map(|f| f.location.as_str()).collect();

    for f in files {
        match existing.get(&f.location) {
            Some(&(id, size, modified, missing))
                if size == f.size as i64 && modified == f.modified && !missing =>
            {
                let _ = id;
                stats.unchanged += 1;
            }
            Some(&(id, _, _, _)) => {
                let (title_id, episode_id) = link(&tx, &f.relative_path)?;
                tx.execute(
                    "UPDATE files SET rel_path = ?1, size = ?2, modified = ?3, \
                     title_id = ?4, episode_id = ?5, missing = 0 WHERE id = ?6",
                    params![
                        f.relative_path,
                        f.size as i64,
                        f.modified,
                        title_id,
                        episode_id,
                        id
                    ],
                )?;
                stats.updated += 1;
            }
            None => {
                let (title_id, episode_id) = link(&tx, &f.relative_path)?;
                tx.execute(
                    "INSERT INTO files (library_id, location, rel_path, size, modified, \
                     title_id, episode_id) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7) \
                     ON CONFLICT(location) DO UPDATE SET library_id = excluded.library_id, \
                     rel_path = excluded.rel_path, size = excluded.size, \
                     modified = excluded.modified, title_id = excluded.title_id, \
                     episode_id = excluded.episode_id, missing = 0",
                    params![
                        library_id,
                        f.location,
                        f.relative_path,
                        f.size as i64,
                        f.modified,
                        title_id,
                        episode_id
                    ],
                )?;
                stats.added += 1;
            }
        }
    }

    for (loc, &(id, _, _, missing)) in &existing {
        if !seen.contains(loc.as_str()) && !missing {
            tx.execute("UPDATE files SET missing = 1 WHERE id = ?1", params![id])?;
            stats.missing += 1;
        }
    }

    tx.commit()?;
    Ok(stats)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{open_in_memory, queries::add_library};
    use crate::scanner::{FileSource, FsSource};

    fn scan_and_index(conn: &mut Connection, lib: i64, dir: &std::path::Path) -> IndexStats {
        let files = FsSource {
            root: dir.to_path_buf(),
        }
        .list()
        .unwrap();
        index_files(conn, lib, &files).unwrap()
    }

    #[test]
    fn rescan_is_idempotent_and_missing_marked() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("Inception (2010).mkv"), b"abc").unwrap();
        std::fs::create_dir_all(dir.path().join("Breaking Bad/Season 1")).unwrap();
        std::fs::write(dir.path().join("Breaking Bad/Season 1/S01E01.mkv"), b"d").unwrap();
        std::fs::write(dir.path().join("Breaking Bad/Season 1/S01E02.mkv"), b"e").unwrap();

        let mut conn = open_in_memory().unwrap();
        let lib = add_library(&conn, &dir.path().to_string_lossy(), None).unwrap();

        let s1 = scan_and_index(&mut conn, lib, dir.path());
        assert_eq!(
            s1,
            IndexStats {
                added: 3,
                updated: 0,
                unchanged: 0,
                missing: 0
            }
        );
        let titles: i64 = conn
            .query_row("SELECT count(*) FROM titles", [], |r| r.get(0))
            .unwrap();
        assert_eq!(titles, 2); // one movie + one series
        let eps: i64 = conn
            .query_row("SELECT count(*) FROM episodes", [], |r| r.get(0))
            .unwrap();
        assert_eq!(eps, 2);

        // Re-scan: nothing changes, no duplicate titles.
        let s2 = scan_and_index(&mut conn, lib, dir.path());
        assert_eq!(
            s2,
            IndexStats {
                added: 0,
                updated: 0,
                unchanged: 3,
                missing: 0
            }
        );
        let titles2: i64 = conn
            .query_row("SELECT count(*) FROM titles", [], |r| r.get(0))
            .unwrap();
        assert_eq!(titles2, 2);

        // Remove a file: it becomes missing, row kept.
        std::fs::remove_file(dir.path().join("Inception (2010).mkv")).unwrap();
        let s3 = scan_and_index(&mut conn, lib, dir.path());
        assert_eq!(s3.missing, 1);
        assert_eq!(s3.unchanged, 2);
        let missing: i64 = conn
            .query_row("SELECT count(*) FROM files WHERE missing = 1", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(missing, 1);
    }
}
