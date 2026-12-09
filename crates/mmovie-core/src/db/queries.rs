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
