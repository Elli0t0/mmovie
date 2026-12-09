//! cargo run -p mmovie-core --example scan_and_match -- <folder>
//! Reads the TMDB read access token from env TMDB_TOKEN.
use mmovie_core::db::{open_in_memory, queries::add_library};
use mmovie_core::images::ImageCache;
use mmovie_core::indexer::index_files;
use mmovie_core::metadata::enrich_pending;
use mmovie_core::scanner::{FileSource, FsSource};
use mmovie_core::tmdb::Tmdb;
use std::sync::{Arc, Mutex};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let folder = std::env::args()
        .nth(1)
        .ok_or("usage: scan_and_match <folder>")?;
    let token = std::env::var("TMDB_TOKEN").map_err(|_| "set TMDB_TOKEN")?;
    let proxy = std::env::var("TMDB_PROXY").ok();

    let mut conn = open_in_memory()?;
    let lib = add_library(&conn, &folder, None)?;
    let files = FsSource {
        root: folder.clone().into(),
    }
    .list()?;
    let stats = index_files(&mut conn, lib, &files)?;
    println!("indexed: {stats:?}");

    let db = Arc::new(Mutex::new(conn));
    let tmdb = Tmdb::new(&token, "en-US", proxy.as_deref())?;
    let images = ImageCache::new(std::env::temp_dir().join("mmovie-images"));
    let matched = enrich_pending(&db, &tmdb, &images, |done, total| {
        println!("metadata {done}/{total}");
    })
    .await?;
    println!("matched {matched} titles");

    let conn = db.lock().unwrap_or_else(|e| e.into_inner());
    let mut stmt =
        conn.prepare("SELECT kind, title, year, tmdb_id, match_status FROM titles ORDER BY title")?;
    let rows = stmt.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, Option<i64>>(2)?,
            r.get::<_, Option<i64>>(3)?,
            r.get::<_, String>(4)?,
        ))
    })?;
    for row in rows {
        let (kind, title, year, tmdb_id, status) = row?;
        println!(
            "{kind} {title} ({}) tmdb={tmdb_id:?} {status}",
            year.unwrap_or(0)
        );
    }
    Ok(())
}
