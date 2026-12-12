fn main() {
    tauri_build::try_build(tauri_build::Attributes::new().plugin(
        "mmovie-android",
        tauri_build::InlinedPlugin::new().commands(&["pickFolder", "listVideos", "play"]),
    ))
    .expect("failed to run tauri-build");
}
