use crate::error::{CoreError, Result};
use std::path::PathBuf;
use walkdir::WalkDir;

pub const VIDEO_EXTS: &[&str] = &[
    "mkv", "mp4", "avi", "mov", "m4v", "webm", "ts", "wmv", "flv", "mpg", "mpeg",
];

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RawFile {
    pub location: String,
    pub relative_path: String,
    pub size: u64,
    pub modified: i64,
}

pub trait FileSource: Send + Sync {
    fn list(&self) -> Result<Vec<RawFile>>;
}

pub struct FsSource {
    pub root: PathBuf,
}

impl FileSource for FsSource {
    fn list(&self) -> Result<Vec<RawFile>> {
        let mut out = Vec::new();
        for entry in WalkDir::new(&self.root)
            .follow_links(false)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if !entry.file_type().is_file() {
                continue;
            }
            let p = entry.path();
            let ext = p
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if !VIDEO_EXTS.contains(&ext.as_str()) {
                continue;
            }
            let meta = entry
                .metadata()
                .map_err(|e| CoreError::Other(e.to_string()))?;
            let rel = p
                .strip_prefix(&self.root)
                .unwrap_or(p)
                .to_string_lossy()
                .replace('\\', "/");
            let modified = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_secs() as i64)
                .unwrap_or(0);
            out.push(RawFile {
                location: p.to_string_lossy().into(),
                relative_path: rel,
                size: meta.len(),
                modified,
            });
        }
        out.sort_by(|a, b| a.relative_path.cmp(&b.relative_path));
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fs_source_filters_extensions() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("Movie (2020).mkv"), b"x").unwrap();
        std::fs::write(dir.path().join("notes.txt"), b"x").unwrap();
        std::fs::create_dir(dir.path().join("Show")).unwrap();
        std::fs::write(dir.path().join("Show/S01E01.MP4"), b"yy").unwrap();
        let files = FsSource {
            root: dir.path().to_path_buf(),
        }
        .list()
        .unwrap();
        assert_eq!(files.len(), 2);
        assert_eq!(files[0].relative_path, "Movie (2020).mkv");
        assert_eq!(files[1].relative_path, "Show/S01E01.MP4");
        assert_eq!(files[1].size, 2);
    }
}
