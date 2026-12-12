# Android

Status: CI builds a signed arm64 APK (`.github/workflows/release.yml`
runs `tauri android init` fresh each build; `src-tauri/gen/` is not
committed). Folder picking/scanning via the Kotlin plugin
(`plugins/tauri-plugin-mmovie-android`, copied into the generated project
by CI) is Step 1 of the correction plan, unverified on device until tested.
Local init on Arch:

```bash
export JAVA_HOME=/usr/lib/jvm/java-17-openjdk
export ANDROID_HOME=$HOME/Android/Sdk
export NDK_HOME=$ANDROID_HOME/ndk/<version>
rustup target add aarch64-linux-android armv7-linux-androideabi \
  i686-linux-android x86_64-linux-android
npm run tauri android init
npm run tauri android dev   # connected device / emulator
```

## Design

- Library folders are picked with the Storage Access Framework
  (`ACTION_OPEN_DOCUMENT_TREE` + persistable URI permission). The Kotlin
  plugin exposes `pickFolder` and `listVideos(treeUri)` returning
  `{location (content:// URI), relativePath, size, modified}`.
- Rust core consumes those through `scanner::AndroidSource`; locations stay
  opaque strings, exactly like desktop paths.
- Playback (M9): `ACTION_VIEW` intent with the content URI, MIME `video/*`,
  `FLAG_GRANT_READ_URI_PERMISSION`, optional package for the chosen player.
- Release: arm64-v8a only, R8 + shrinkResources, keep rules in
  `packaging/android/proguard-rules.pro` (copy into gen/android app module).
- rusqlite `bundled` must be verified on all four Android targets during
  the first `tauri android build`.

## Player progress matrix (M9, verify on device — do not assume)

| Player | Package | Resume extra | Returns progress | Notes |
|---|---|---|---|---|
| mpv-android | is.xyz.mpv | TBD | TBD | |
| MX Player | com.mxtech.videoplayer.ad | TBD | TBD | |
| VLC | org.videolan.vlc | TBD | TBD | |
| System chooser | (none) | unverified | No — fallback prompt | Tested 2026-12-12: plays, "Mark as watched?" prompt on return |
