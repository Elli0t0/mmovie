use crate::error::Result;
use rusqlite::{params, Connection, OptionalExtension};

pub fn get(conn: &Connection, key: &str) -> Result<Option<String>> {
    let v = conn
        .query_row(
            "SELECT value FROM settings WHERE key = ?1",
            params![key],
            |r| r.get(0),
        )
        .optional()?;
    Ok(v)
}

pub fn set(conn: &Connection, key: &str, value: &str) -> Result<()> {
    conn.execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2) \
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![key, value],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;

    #[test]
    fn roundtrip() {
        let conn = open_in_memory().unwrap();
        assert_eq!(get(&conn, "tmdb_language").unwrap(), None);
        set(&conn, "tmdb_language", "en-US").unwrap();
        set(&conn, "tmdb_language", "fa-IR").unwrap();
        assert_eq!(
            get(&conn, "tmdb_language").unwrap().as_deref(),
            Some("fa-IR")
        );
    }
}
