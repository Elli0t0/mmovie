pub mod android;
#[cfg(unix)]
pub mod mpv_ipc;

use crate::error::Result;
use rusqlite::{params, Connection};

#[derive(Debug, Clone, Copy)]
pub struct Progress {
    pub position: f64,
    pub duration: f64,
    pub finished: bool,
}

/// Watched rule: finished, or >= 90%, or within last 120 s of a long file.
pub fn is_watched(p: Progress) -> bool {
    if p.finished {
        return true;
    }
    if p.duration <= 0.0 {
        return false;
    }
    p.position >= 0.9 * p.duration || p.position >= p.duration - 120.0
}

pub fn apply_progress(conn: &Connection, file_id: i64, p: Progress) -> Result<()> {
    let watched = is_watched(p);
    let already = watched && crate::db::queries::was_watched(conn, file_id);
    let progress = if watched { 0.0 } else { p.position.max(0.0) };
    conn.execute(
        "INSERT INTO watch_state (file_id, progress_seconds, duration_seconds, \
         is_watched, last_played_at) VALUES (?1, ?2, ?3, ?4, unixepoch()) \
         ON CONFLICT(file_id) DO UPDATE SET progress_seconds = excluded.progress_seconds, \
         duration_seconds = CASE WHEN excluded.duration_seconds > 0 \
             THEN excluded.duration_seconds ELSE duration_seconds END, \
         is_watched = excluded.is_watched, last_played_at = unixepoch()",
        params![file_id, progress, p.duration, watched as i64],
    )?;
    if watched && !already {
        crate::db::queries::log_watch(conn, file_id)?;
    }
    Ok(())
}

/// (location, resume_seconds, player_linux_path) for a file.
pub fn play_info(conn: &Connection, file_id: i64) -> Result<(String, f64, String)> {
    let (location, resume) = conn.query_row(
        "SELECT f.location, CASE WHEN COALESCE(w.is_watched,0)=1 THEN 0 \
         ELSE COALESCE(w.progress_seconds,0) END \
         FROM files f LEFT JOIN watch_state w ON w.file_id = f.id WHERE f.id = ?1",
        params![file_id],
        |r| Ok((r.get::<_, String>(0)?, r.get::<_, f64>(1)?)),
    )?;
    let player = crate::settings::get(conn, "player_linux_path")?
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "mpv".into());
    Ok((location, resume, player))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{open_in_memory, queries::add_library};

    fn setup() -> (Connection, i64) {
        let conn = open_in_memory().unwrap();
        let lib = add_library(&conn, "/tmp", None).unwrap();
        conn.execute("INSERT INTO titles (kind, title) VALUES ('movie','M')", [])
            .unwrap();
        let tid = conn.last_insert_rowid();
        conn.execute(
            "INSERT INTO files (library_id, location, rel_path, size, modified, title_id) \
             VALUES (?1,'/tmp/m.mkv','m.mkv',1,1,?2)",
            params![lib, tid],
        )
        .unwrap();
        let fid = conn.last_insert_rowid();
        (conn, fid)
    }

    #[test]
    fn progress_saved_and_resumed() {
        let (conn, fid) = setup();
        apply_progress(
            &conn,
            fid,
            Progress {
                position: 600.0,
                duration: 3600.0,
                finished: false,
            },
        )
        .unwrap();
        let (_, resume, player) = play_info(&conn, fid).unwrap();
        assert_eq!(resume, 600.0);
        assert_eq!(player, "mpv");
    }

    #[test]
    fn ninety_percent_marks_watched_and_resets() {
        let (conn, fid) = setup();
        apply_progress(
            &conn,
            fid,
            Progress {
                position: 3300.0,
                duration: 3600.0,
                finished: false,
            },
        )
        .unwrap();
        let (watched, progress): (i64, f64) = conn
            .query_row(
                "SELECT is_watched, progress_seconds FROM watch_state WHERE file_id=?1",
                params![fid],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!((watched, progress), (1, 0.0));
    }

    #[test]
    fn finished_marks_watched() {
        assert!(is_watched(Progress {
            position: 10.0,
            duration: 3600.0,
            finished: true
        }));
        assert!(!is_watched(Progress {
            position: 10.0,
            duration: 3600.0,
            finished: false
        }));
    }
}
