//! Android playback intent specification. The Kotlin plugin turns this into
//! an ACTION_VIEW intent; progress-return extras differ per player and are
//! UNVERIFIED until tested on device (see docs/ANDROID.md matrix).

use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AndroidPlayIntent {
    pub action: &'static str,
    pub data_uri: String,
    pub mime: &'static str,
    pub grant_read: bool,
    /// Chosen player package, or None for the system chooser.
    pub package: Option<String>,
    /// Resume position in milliseconds (extra key is player-specific).
    pub start_ms: i64,
}

pub fn play_intent(
    location: &str,
    resume_seconds: f64,
    player_package: Option<&str>,
) -> AndroidPlayIntent {
    AndroidPlayIntent {
        action: "android.intent.action.VIEW",
        data_uri: location.to_string(),
        mime: "video/*",
        grant_read: true,
        package: player_package.filter(|p| !p.is_empty()).map(str::to_string),
        start_ms: (resume_seconds.max(0.0) * 1000.0) as i64,
    }
}

/// Known player packages for the Settings picker.
pub const KNOWN_PLAYERS: &[(&str, &str)] = &[
    ("System chooser", ""),
    ("mpv-android", "is.xyz.mpv"),
    ("MX Player", "com.mxtech.videoplayer.ad"),
    ("MX Player Pro", "com.mxtech.videoplayer.pro"),
    ("VLC", "org.videolan.vlc"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intent_with_player_and_resume() {
        let i = play_intent("content://x/1", 61.5, Some("is.xyz.mpv"));
        assert_eq!(i.start_ms, 61500);
        assert_eq!(i.package.as_deref(), Some("is.xyz.mpv"));
        assert!(i.grant_read);
    }

    #[test]
    fn empty_package_means_chooser() {
        let i = play_intent("content://x/1", -5.0, Some(""));
        assert_eq!(i.package, None);
        assert_eq!(i.start_ms, 0);
    }
}
