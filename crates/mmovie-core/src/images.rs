use crate::error::Result;
use std::path::{Path, PathBuf};

/// Downloads TMDB images once into `<dir>/posters|backdrops/<file>` and
/// returns the path relative to `<dir>` (stored in the DB).
pub struct ImageCache {
    dir: PathBuf,
}

impl ImageCache {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// `tmdb_path` like "/abc.jpg"; `kind` is "posters", "backdrops" or "cast".
    pub async fn ensure(
        &self,
        http: &reqwest::Client,
        kind: &str,
        tmdb_path: &str,
    ) -> Result<Option<String>> {
        let file = tmdb_path.trim_start_matches('/');
        if file.is_empty() || file.contains('/') {
            return Ok(None);
        }
        let rel = format!("{kind}/{file}");
        let dest = self.dir.join(&rel);
        if let Ok(m) = std::fs::metadata(&dest) {
            if m.len() > 0 {
                return Ok(Some(rel));
            }
            let _ = std::fs::remove_file(&dest);
        }
        let size = match kind {
            "backdrops" => "w1280",
            "cast" => "w185",
            _ => "w500",
        };
        let url = format!("https://image.tmdb.org/t/p/{size}/{file}");
        let bytes = http
            .get(&url)
            .send()
            .await?
            .error_for_status()?
            .bytes()
            .await?;
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent)?;
        }
        // Write to a temp name then rename, so a crash never leaves a
        // half-written image that later looks cached.
        let tmp = dest.with_extension("part");
        std::fs::write(&tmp, &bytes)?;
        std::fs::rename(&tmp, &dest)?;
        Ok(Some(rel))
    }

    /// Total bytes of cached images (Settings display).
    pub fn size_bytes(&self) -> u64 {
        fn walk(dir: &Path) -> u64 {
            let mut total = 0;
            if let Ok(entries) = std::fs::read_dir(dir) {
                for e in entries.flatten() {
                    let p = e.path();
                    if p.is_dir() {
                        total += walk(&p);
                    } else if let Ok(m) = e.metadata() {
                        total += m.len();
                    }
                }
            }
            total
        }
        walk(&self.dir)
    }

    pub fn clear(&self) -> Result<()> {
        for kind in ["posters", "backdrops", "cast"] {
            let d = self.dir.join(kind);
            if d.exists() {
                std::fs::remove_dir_all(&d)?;
            }
        }
        Ok(())
    }
}
