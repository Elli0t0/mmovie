# Status checklist (Step 5, 2026-12-13, v0.2.6 + Phase F (unreleased))

Honest state per milestone. "Done" = implemented and, where a device
is involved, accepted on the user's phone. CI green alone is not done.

| Milestone | State | Notes |
|---|---|---|
| M0 Bootstrap | Done | CI, versioning, size report |
| M1 Parser | Done | 30 tests; glued `ShowS01E02` not a marker |
| M2 Database/scanner/indexer | Done | Schema per spec, incremental, dedup |
| M3 TMDB/matcher/images | Partial | Code + fixture tests; live TMDB only via user's token on device, posters not yet confirmed by user |
| M4 Shell + Library UI | Done | Filters/sort/search added in Step 4.3 |
| M5 Details/Collections | Done | Rename/reorder added in Step 4.4 |
| M6 Linux playback (mpv IPC) | Partial | Implemented + unit tests; not yet confirmed on user's Arch machine with real mpv |
| M7 Polish/packaging | Done | AppImage + PKGBUILD; AUR not published (optional) |
| M8 Android scan | Done | SAF pick/list/scan accepted on phone 2026-12-12 (12 movies/34 series/409 episodes) |
| M9 Android playback | Partial | System chooser plays + watched prompt accepted 2026-12-12; mpv/MX/VLC progress return and resume extras unverified |
| M10 Release | Done | Signed APK + AppImage per tag; APK named from tag since 0.1.5 |

## Still open
- Phone acceptance unconfirmed for 0.1.2–0.1.8 changes (R8, safe-area,
  Settings, filters, collections, toast, api refactor) and APK size
  after R8 (before: 11.4 MB).
- Desktop folder picker implemented (Phase F), awaiting Arch test.
- Inter Variable bundled, latin subset only (Step 6 Phase 2, ~48 KB woff2). Visual redesign implemented, awaiting device acceptance.
- Typed API: hand-written single `api` object; ts-rs/specta not adopted.
- `src-tauri/gen/android` generated in CI, not committed.
- Keystore artifact from generating run: delete (auto-expires).

Phases A–E implemented, awaiting phone acceptance (see QA.md).
