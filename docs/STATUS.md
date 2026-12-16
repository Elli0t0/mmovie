# Status checklist (Step 7, 2026-12-16, v0.4.2 + Phase B unreleased)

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

Phases A–F and G1–G8 implemented, awaiting phone acceptance (see QA.md).

## Step 6 (UI rebuild + Arch scroll lag + data fixes)
| Phase | State | Notes |
|---|---|---|
| 0 Measure | Implemented-awaiting-device | PerfMeter (`?perf=1`/`MMOVIE_PERF=1`), `MMOVIE_GPU` switch, perf-matrix script + QA table. No fps numbers yet — owner runs on Arch. |
| 1 Performance P1–P7 | Implemented-awaiting-device | Sync image URLs, slim TitleCard + home_feed (list payload −87% synthetic), fixed-height virtual grid, ambient layer, w780 backdrop thumbs, throttled progress invalidation. Scroll smoothness NOT claimed. |
| 2 Visual redesign | Implemented-awaiting-device | Inter latin bundled (~48 KB), gold accent, poster-first cards, desktop two-column Details. No screenshots verified here. |
| 3 Data/matching | Implemented-awaiting-device | Apostrophe normalize + one-shot rematch, hidden titles (migration 0010) + hide/restore UI, junk-name detector, no-year obscure-old rejection, missing-year repair, IMDb reset tests, cache invalidation. 95 core tests. |
| 4 Verification | Partial | Gates run in CI/local; owner acceptance checklist in QA.md open. |

## Step 7 (UI v2 calm + bugs)
| Phase | State | Notes |
|---|---|---|
| A Bugs | Implemented-awaiting-device | Portaled sheets, Details top bar, dirty-only Save bar, nav alignment, hero buttons, Diagnostics + cheap year repair, Library 3 cols on phones, one rating group. Released as 0.4.2; owner screenshots pending. |
| B Calm cinema | Implemented-awaiting-device | Neutral `--color-bg` canvas everywhere, solid gold accent, eased scrim to exactly bg (Home hero + Details), poster glow opt-in Subtle (default Off, Settings → Appearance), poster-beside-title Details at all sizes, sentence-case type, compact Random pick row, calm motion. No screenshots verified here. |
| C Checks | Partial | Gates run locally/CI; owner acceptance checklist in QA.md open. Arch perf-matrix numbers still missing — smoothness NOT claimed. |

## Step 8 (review bugs + episodes redesign)
| Phase | State | Notes |
|---|---|---|
| A Next-up | Implemented-awaiting-device | findNextUp/findPrimary/orderedSeasons: Specials never next-up, sorted last; onSeasonWatched(ids, watched). |
| B SQL | Implemented-awaiting-device | Next-up tie-break + unwatched candidates; one row per episode with two files; bulk mark writes no watch_log; unwatch drops fresh (<10 min) diary row. Tests added. |
| C Small UI | Implemented-awaiting-device | Bookmark icon button replaces Watchlist row (sheet kept); Back falls back to Home without history. |
| E Episodes | Implemented-awaiting-device | Flat list, season select, progress line, still thumbnails (w300 cache kind + cache_stills command, max 4 concurrent, silent offline), Up-next row, episode_stills setting (default on). Scroll fps with seeded series NOT measured here. |
