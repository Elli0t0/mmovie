use super::Progress;
use crate::error::{CoreError, Result};
use serde_json::{json, Value};
use std::{
    path::{Path, PathBuf},
    process::Stdio,
    time::{Duration, Instant},
};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::UnixStream,
    process::Command,
};

/// Env vars an AppImage runtime injects into the app process. If mpv
/// inherits them, its loader picks up the AppImage's bundled libraries
/// (LD_LIBRARY_PATH/LD_PRELOAD) and it dies before opening the IPC socket.
const APPIMAGE_ENV_VARS: [&str; 6] = [
    "LD_LIBRARY_PATH",
    "LD_PRELOAD",
    "APPDIR",
    "APPIMAGE",
    "ARGV0",
    "OWD",
];

fn should_remove_env(key: &str) -> bool {
    APPIMAGE_ENV_VARS.contains(&key)
}

/// Last `n` non-empty lines of mpv's stderr log, for error messages.
fn stderr_tail(log: &Path, n: usize) -> String {
    let Ok(text) = std::fs::read_to_string(log) else {
        return String::new();
    };
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    lines[lines.len().saturating_sub(n)..].join("\n")
}

pub struct PlayRequest {
    pub mpv_bin: String,
    pub location: String,
    pub start_secs: f64,
}

/// Spawns mpv, streams progress. `on_progress` is throttled to every >= 5 s
/// and ALWAYS called once more at exit.
pub async fn play(req: PlayRequest, mut on_progress: impl FnMut(Progress) + Send) -> Result<()> {
    let sock: PathBuf =
        std::env::temp_dir().join(format!("mmovie-mpv-{}.sock", std::process::id()));
    let _ = std::fs::remove_file(&sock);

    // mpv stderr goes to a temp log: a pipe nobody drains could block mpv
    // mid-playback, and the tail makes early-exit errors diagnosable.
    let log: PathBuf = std::env::temp_dir().join(format!("mmovie-mpv-{}.log", std::process::id()));
    let stderr = std::fs::File::create(&log)
        .map(Stdio::from)
        .unwrap_or_else(|_| Stdio::null());

    let mut cmd = Command::new(&req.mpv_bin);
    cmd.arg(format!("--input-ipc-server={}", sock.display()))
        .arg("--force-window=yes")
        .arg("--idle=no")
        .arg(format!("--start={}", req.start_secs.max(0.0)))
        .arg("--")
        .arg(&req.location)
        .stderr(stderr)
        .kill_on_drop(false);
    for key in APPIMAGE_ENV_VARS {
        if should_remove_env(key) {
            cmd.env_remove(key);
        }
    }
    let mut child = cmd
        .spawn()
        .map_err(|e| CoreError::Other(format!("failed to start mpv: {e}")))?;

    let deadline = Instant::now() + Duration::from_secs(15);
    let stream = loop {
        match UnixStream::connect(&sock).await {
            Ok(s) => break s,
            Err(_) => {
                if let Ok(Some(status)) = child.try_wait() {
                    let tail = stderr_tail(&log, 5);
                    let _ = std::fs::remove_file(&log);
                    return Err(CoreError::Other(if tail.is_empty() {
                        format!("mpv exited early ({status})")
                    } else {
                        format!("mpv exited early ({status}): {tail}")
                    }));
                }
                if Instant::now() >= deadline {
                    let _ = child.kill().await;
                    let tail = stderr_tail(&log, 5);
                    let _ = std::fs::remove_file(&log);
                    return Err(CoreError::Other(if tail.is_empty() {
                        "mpv did not open its IPC socket within 15s".to_string()
                    } else {
                        format!("mpv did not open its IPC socket within 15s: {tail}")
                    }));
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        }
    };
    let (rd, mut wr) = stream.into_split();
    for (id, prop) in [(1, "time-pos"), (2, "duration"), (3, "eof-reached")] {
        let cmd = json!({"command": ["observe_property", id, prop]});
        wr.write_all(format!("{cmd}\n").as_bytes()).await?;
    }

    let (mut pos, mut dur, mut eof) = (req.start_secs, 0.0_f64, false);
    let mut last_emit = Instant::now();
    let mut lines = BufReader::new(rd).lines();
    while let Ok(Some(line)) = lines.next_line().await {
        let Ok(v) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        if v["event"] == "property-change" {
            match v["name"].as_str() {
                Some("time-pos") => {
                    if let Some(x) = v["data"].as_f64() {
                        pos = x
                    }
                }
                Some("duration") => {
                    if let Some(x) = v["data"].as_f64() {
                        dur = x
                    }
                }
                Some("eof-reached") => eof = v["data"].as_bool().unwrap_or(false),
                _ => {}
            }
            if last_emit.elapsed() >= Duration::from_secs(5) {
                on_progress(Progress {
                    position: pos,
                    duration: dur,
                    finished: false,
                });
                last_emit = Instant::now();
            }
        }
    }
    let _ = child.wait().await;
    let _ = std::fs::remove_file(&sock);
    let _ = std::fs::remove_file(&log);
    on_progress(Progress {
        position: pos,
        duration: dur,
        finished: eof,
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appimage_env_vars_are_scrubbed() {
        for key in [
            "LD_LIBRARY_PATH",
            "LD_PRELOAD",
            "APPDIR",
            "APPIMAGE",
            "ARGV0",
            "OWD",
        ] {
            assert!(should_remove_env(key), "{key} must be removed");
        }
        for key in [
            "PATH",
            "HOME",
            "DISPLAY",
            "WAYLAND_DISPLAY",
            "XDG_RUNTIME_DIR",
        ] {
            assert!(!should_remove_env(key), "{key} must be kept");
        }
    }

    #[test]
    fn stderr_tail_keeps_last_lines() {
        let log = std::env::temp_dir().join(format!("mmovie-test-{}.log", std::process::id()));
        std::fs::write(&log, "one\ntwo\n\nthree\nfour\n").unwrap();
        assert_eq!(stderr_tail(&log, 2), "three\nfour");
        assert_eq!(stderr_tail(&log, 10), "one\ntwo\nthree\nfour");
        let _ = std::fs::remove_file(&log);
        assert_eq!(stderr_tail(&log, 5), "");
    }
}
