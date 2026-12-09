# Android

Status: foundation code ready; `tauri android init` NOT yet run — it needs
a machine with JDK 17 + Android SDK/NDK, which the dev VM does not have.
Run once on Arch (or in CI) and commit `src-tauri/gen/android`:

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
