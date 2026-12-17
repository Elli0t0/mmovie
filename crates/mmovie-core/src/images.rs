use crate::error::Result;
use std::path::{Path, PathBuf};

/// Downloads TMDB images once into `<dir>/posters|backdrops/<file>` and
/// returns the path relative to `<dir>` (stored in the DB).
#[derive(Clone)]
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

    /// `tmdb_path` like "/abc.jpg"; `kind` is "posters", "backdrops",
    /// "backdrops_sm" (w780 tile thumb), "cast" or "stills".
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
        let size = tmdb_size(kind);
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
        // Unique temp name: parallel titles may fetch the same image
        // (shared cast photo / duplicate match) at the same time.
        static TMP_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let seq = TMP_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let tmp = dest.with_extension(format!("part-{}-{seq}", std::process::id()));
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

    /// Is `rel` (e.g. "backdrops_sm/abc.jpg") already cached non-empty?
    pub fn has_cached(&self, rel: &str) -> bool {
        std::fs::metadata(self.dir.join(rel))
            .map(|m| m.len() > 0)
            .unwrap_or(false)
    }

    pub fn clear(&self) -> Result<()> {
        for kind in ["posters", "backdrops", "backdrops_sm", "cast", "stills"] {
            let d = self.dir.join(kind);
            if d.exists() {
                std::fs::remove_dir_all(&d)?;
            }
        }
        Ok(())
    }
}

/// TMDB image size per cache kind (Phase 1.6: tiles get w780, not w1280).
fn tmdb_size(kind: &str) -> &'static str {
    match kind {
        "backdrops" => "w1280",
        "backdrops_sm" => "w780",
        "cast" => "w185",
        "stills" => "w300",
        _ => "w500",
    }
}

/// Dominant (vibrant-weighted) color of a JPEG as "#rrggbb".
/// Samples pixels, buckets by 4 bits/channel, scores buckets by
/// count × (0.3 + saturation) so a grey/black background does not
/// always win over the poster's actual color.
pub fn dominant_color_jpeg(bytes: &[u8]) -> Option<String> {
    let mut decoder = jpeg_decoder::Decoder::new(std::io::Cursor::new(bytes));
    let pixels = decoder.decode().ok()?;
    let info = decoder.info()?;
    let channels = match info.pixel_format {
        jpeg_decoder::PixelFormat::L8 => 1,
        jpeg_decoder::PixelFormat::L16 => 2,
        jpeg_decoder::PixelFormat::RGB24 => 3,
        jpeg_decoder::PixelFormat::CMYK32 => 4,
    };
    dominant_from_pixels(&pixels, channels)
}

fn dominant_from_pixels(pixels: &[u8], channels: usize) -> Option<String> {
    if channels == 0 || pixels.len() < channels {
        return None;
    }
    // bucket -> (count, sum r, sum g, sum b)
    let mut buckets = std::collections::HashMap::<(u8, u8, u8), (u64, u64, u64, u64)>::new();
    let total = pixels.len() / channels;
    let step = (total / 4096).max(1);
    let mut i = 0;
    while i < total {
        let px = &pixels[i * channels..i * channels + channels];
        let (r, g, b) = match channels {
            1 => (px[0], px[0], px[0]),
            2 => (px[0], px[0], px[0]),
            4 => {
                let (c, m, y, k) = (px[0] as u32, px[1] as u32, px[2] as u32, px[3] as u32);
                (
                    ((255 - c) * (255 - k) / 255) as u8,
                    ((255 - m) * (255 - k) / 255) as u8,
                    ((255 - y) * (255 - k) / 255) as u8,
                )
            }
            _ => (px[0], px[1], px[2]),
        };
        let e = buckets.entry((r >> 4, g >> 4, b >> 4)).or_default();
        e.0 += 1;
        e.1 += r as u64;
        e.2 += g as u64;
        e.3 += b as u64;
        i += step;
    }
    let (_, (count, sr, sg, sb)) = buckets.into_iter().max_by(|a, b| {
        let score = |v: &(u64, u64, u64, u64)| {
            let (r, g, b) = (v.1 / v.0, v.2 / v.0, v.3 / v.0);
            let max = r.max(g).max(b) as f64;
            let min = r.min(g).min(b) as f64;
            let sat = if max == 0.0 { 0.0 } else { (max - min) / max };
            v.0 as f64 * (0.3 + sat)
        };
        score(&a.1)
            .partial_cmp(&score(&b.1))
            .unwrap_or(std::cmp::Ordering::Equal)
    })?;
    Some(format!(
        "#{:02x}{:02x}{:02x}",
        sr / count,
        sg / count,
        sb / count
    ))
}

impl ImageCache {
    /// Ambient color of a cached poster (relative path), if readable.
    pub fn ambient_for(&self, rel: &str) -> Option<String> {
        let bytes = std::fs::read(self.dir.join(rel)).ok()?;
        dominant_color_jpeg(&bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tmdb_sizes_per_kind() {
        assert_eq!(tmdb_size("posters"), "w500");
        assert_eq!(tmdb_size("backdrops"), "w1280");
        assert_eq!(tmdb_size("backdrops_sm"), "w780");
        assert_eq!(tmdb_size("cast"), "w185");
        assert_eq!(tmdb_size("stills"), "w300");
    }

    #[test]
    fn clear_removes_stills() {
        let dir = tempfile::tempdir().unwrap();
        let cache = ImageCache::new(dir.path().to_path_buf());
        for kind in ["posters", "stills"] {
            let d = dir.path().join(kind);
            std::fs::create_dir_all(&d).unwrap();
            std::fs::write(d.join("a.jpg"), b"x").unwrap();
        }
        assert!(cache.size_bytes() >= 2);
        cache.clear().unwrap();
        assert!(!dir.path().join("stills").exists());
        assert!(!dir.path().join("posters").exists());
        assert_eq!(cache.size_bytes(), 0);
    }

    #[test]
    fn dominant_prefers_vibrant_over_grey() {
        // 75% grey, 25% red -> red wins on saturation weight.
        let mut px = Vec::new();
        for _ in 0..300 {
            px.extend_from_slice(&[120, 120, 120]);
        }
        for _ in 0..100 {
            px.extend_from_slice(&[210, 30, 40]);
        }
        assert_eq!(dominant_from_pixels(&px, 3).as_deref(), Some("#d21e28"));
        assert_eq!(dominant_from_pixels(&[], 3), None);
        assert_eq!(dominant_color_jpeg(b"not a jpeg"), None);
    }

    #[test]
    fn dominant_decodes_synthetic_jpeg() {
        // 32x32 solid (200,30,40) JPEG generated with Pillow.
        const JPEG: &[u8] = include!("test_poster_jpeg.inc");
        let color = dominant_color_jpeg(JPEG).unwrap();
        let (r, g, b) = (
            u8::from_str_radix(&color[1..3], 16).unwrap(),
            u8::from_str_radix(&color[3..5], 16).unwrap(),
            u8::from_str_radix(&color[5..7], 16).unwrap(),
        );
        assert!((r as i32 - 200).abs() < 12, "{color}");
        assert!((g as i32 - 30).abs() < 12, "{color}");
        assert!((b as i32 - 40).abs() < 12, "{color}");
    }
}
