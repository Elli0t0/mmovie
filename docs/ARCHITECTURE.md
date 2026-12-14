# Architecture

## Principles

1. `mmovie-core` is a pure Rust library with **no Tauri dependency**, so all
   business logic (filename parsing, scanning, indexing, SQLite, TMDB,
   image cache, mpv control, progress rules) is unit-testable with plain
   `cargo test`.
2. `src-tauri` is a thin shell: Tauri commands convert between the UI and
   core calls. No business logic there.
3. The frontend (`ui/`, React + TypeScript) is presentation only.

## Scanning abstraction

Scanning sits behind a `FileSource` trait because Android Scoped Storage
forbids `std::fs` on user folders:

- Linux: `FsSource` (walkdir over a real path).
- Android: a Kotlin plugin lists files via SAF (`content://` tree URIs).

Both produce `RawFile { location, relative_path, size, modified }`; the
parser and indexer are identical on both platforms. `location` is an opaque
string everywhere except in the player backend.

## Storage

SQLite (rusqlite, bundled) in the app data dir, one connection behind
`Arc<Mutex<_>>`, WAL + foreign keys on, accessed from async code via
`spawn_blocking`. Schema: see DATABASE.md (M2).

Images are downloaded once to `<app_data>/images/posters|backdrops/` and
served to the UI through Tauri's asset protocol, scoped to that directory.

## Playback

No embedded player.

- Linux: system `mpv`, controlled over its JSON IPC socket (position,
  resume, watched rule, next episode).
- Android: external player via Intent; progress depends on the player
  (see ANDROID.md, M9).

Progress rules: save at most every 5 s, flush on exit, watched at >= 90%
(or >= duration - 120 s), progress reset when watched.

## UI

Flat, solid, dark. No glassmorphism, no blur, no translucent panels.
Design tokens live in `ui/src/styles/index.css`.

## Milestones

M0 bootstrap, M1 parser, M2 DB/scanner/indexer, M3 TMDB, M4 shell+library UI,
M5 details/collections, M6 Linux playback, M7 polish/packaging,
M8 Android foundation, M9 Android playback, M10 release.

## Phase A–F additions

- Migration `0002_parsed_title.sql`: `titles.parsed_title` (stable rescan
  key) + `title_files` view (available files per title).
- UI stores: zustand toast store + jobs store (scan/metadata progress).
- Desktop folder picker via `tauri-plugin-dialog`; Android uses SAF plugin.
- CSP set in `tauri.conf.json`; posters via asset protocol.
