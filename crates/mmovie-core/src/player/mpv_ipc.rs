use super::Progress;
use crate::error::{CoreError, Result};
use serde_json::{json, Value};
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::UnixStream,
    process::Command,
};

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

    let mut child = Command::new(&req.mpv_bin)
        .arg(format!("--input-ipc-server={}", sock.display()))
        .arg("--force-window=yes")
        .arg("--idle=no")
        .arg(format!("--start={}", req.start_secs.max(0.0)))
        .arg("--")
        .arg(&req.location)
        .kill_on_drop(false)
        .spawn()
        .map_err(|e| CoreError::Other(format!("failed to start mpv: {e}")))?;

    let deadline = Instant::now() + Duration::from_secs(5);
    let stream = loop {
        match UnixStream::connect(&sock).await {
            Ok(s) => break s,
            Err(_) if Instant::now() < deadline => {
                tokio::time::sleep(Duration::from_millis(100)).await
            }
            Err(e) => {
                let _ = child.kill().await;
                return Err(CoreError::Other(format!("mpv IPC not available: {e}")));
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
    on_progress(Progress {
        position: pos,
        duration: dur,
        finished: eof,
    });
    Ok(())
}
