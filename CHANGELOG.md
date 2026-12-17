# Changelog

All notable changes to mmovie are documented here.
Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
Versioning: PATCH runs 0-10, then MINOR bumps and PATCH resets to 0
(e.g. 0.0.10 -> 0.1.0). See scripts/bump-version.sh.

## [0.5.8] - 2026-12-17

### Fixed
- Android crash switching tabs (scrollTo Promise treated as effect cleanup).

## [0.5.7] - 2026-12-17

### Fixed
- Black screen switching tabs on Android (flex min-height).
- Error screen with Reload instead of blank page on crash.
- Matching ~8x faster: 8 titles in parallel, images concurrent.

## [0.5.6] - 2026-12-17

### Fixed
- Scroll position carried across tabs (black Library after scrolling Home).

## [0.5.5] - 2026-12-17

### Fixed
- Arch: mpv launch from AppImage (clean env, real error shown).
- Backdrop vertical seam on desktop.

## [0.5.4] - 2026-12-16

### Changed
- Compact Binger-style episodes (season accordions) and Details.
- Swipe to dismiss "Finished watching?" prompt.

## [0.5.3] - 2026-12-16

### Fixed (Step 8)
- Episodes redesign with stills, Specials never next-up.
- Next-up/diary/duplicate-episode SQL fixes, bookmark button.

## [0.5.2] - 2026-12-16

### Fixed
- Internal version now matches release (was 0.4.4 in 0.5.1).
- Details title clipped by backdrop; mosaic tile seam.

## [0.5.1] - 2026-12-16

### Fixed
- Black screen on launch (duplicate routes outside Routes).

## [0.5.0] - 2026-12-16

### Changed (Step 7 Phase B)
- Calm neutral UI, smooth backdrop scrim, solid gold buttons.
- Poster colour glow off by default (Settings > Appearance).

## [0.4.2] - 2026-12-16

### Fixed (Step 7 Phase A)
- Sheets above nav, Details top bar, Settings dirty save bar, nav alignment.
- Library 3 columns on phones, one rating, Diagnostics + year repair.

## [0.4.1] - 2026-12-16

### Fixed (Step 6 Phase 3)
- Apostrophe matching, hide junk titles, safer auto-match, missing years repair.

## [0.4.0] - 2026-12-15

### Changed (Step 6 Phase 2)
- Visual redesign: Inter, gold accent, poster-first cards, desktop two-column Details.

## [0.3.10] - 2026-12-15

### Changed (Step 6 Phase 0+1)
- Perf: sync image URLs, slim list data, home feed, fixed grid, ambient layer, backdrop thumbs.
- Perf meter and MMOVIE_GPU switch.

## [0.3.9] - 2026-12-15

### Fixed
- Arch build link error (aws-lc removed, ring provider).
- One-line install script.

## [0.3.8] - 2026-12-15

### Fixed
- Arch PKGBUILD version sync (install 404).
- Library star rendering.

## [0.3.7] - 2026-12-15

### Added (G8 Extras)
- Random pick on Home: shuffle unwatched, Play/Details/Reroll.

## [0.3.6] - 2026-12-15

### Added
- Details full-page poster-color background and accents.
- Colors backfill for all titles automatically.
- IMDb rating via OMDb key in Settings.

## [0.3.5] - 2026-12-15

### Added (G7 Watchlist)
- Watchlist toggle on Details/Home, Watchlist page from Collections.
- Letterboxd CSV import with not-in-library grid.

## [0.3.4] - 2026-12-15

### Added
- Details page follows poster color (dominant color, stored, glow gradient).
- Fetch posters backfills colors for existing titles.

## [0.3.3] - 2026-12-15

### Added (G6 Recap)
- Recap page from Diary: stats, heatmap, genre bars, histogram, achievements.

## [0.3.2] - 2026-12-15

### Added (G5 Diary)
- Watch log + Diary tab with month sections.
- Details poster fixed width portrait.

## [0.3.1] - 2026-12-15

### Added
- Cast photos (downloaded, cached; Fetch posters backfills existing titles).
- Details poster is portrait 2:3 again.

## [0.3.0] - 2026-12-15

### Added (G4 Franchises, awaiting phone acceptance)
- TMDB collection stored on match; Collections Franchises tab with
  Next in the series. Existing titles need re-match to populate.

## [0.2.10] - 2026-12-15

### Changed (G3 Details v2, awaiting phone acceptance)
- Full-bleed hero, spaced title, score ring, + List, cast row.

## [0.2.9] - 2026-12-15

### Added (G2 Library v2, awaiting phone acceptance)
- Dropdown pills: kind, genres from DB, decades, runtime, sort.

## [0.2.8] - 2026-12-14

### Added (G1 Home hero, awaiting phone acceptance)
- Rotating hero with backdrop, score ring, Play/Details/+List, swipe.
- Recently added mosaic, Film of the day, On this day (release_date stored).

## [0.2.7] - 2026-12-14

### Added (Phase F desktop, awaiting verification)
- Desktop folder picker (dialog plugin), WebKitGTK blank-window workaround,
  real CSP, docs/QA.md checklist, STATUS/ARCHITECTURE refresh.

## [0.2.6] - 2026-12-14

### Changed (Phase E Home/Collections/Settings, awaiting phone acceptance)
- Home sections: Continue, Recent movies/series, Favorites; landscape
  continue cards that play on Android.
- Collections: empty state, rename/delete sheet, poster grid + reorder.
- Settings: readable folder names, busy states, toasts, stats tiles, version.

## [0.2.5] - 2026-12-14

### Changed (Phase D Details, awaiting phone acceptance)
- Back button, Play/Resume primary, favorite toggle, rating stars row.
- Series: Resume next episode, season chips, tap-row episodes, mark season.
- Fix match always available + Retry auto-match; collections as chips.

## [0.2.4] - 2026-12-14

### Changed (Phase C Library, awaiting phone acceptance)
- Filters in bottom sheet; chips + search header; grid gets most of screen.
- URL filter state + scroll restore; measured virtual rows (no blank gap).
- Poster cards: hairline border, year/runtime, gold rating, unmatched badge.

## [0.2.3] - 2026-12-14

### Added (Phase B design system, awaiting phone acceptance)
- Toast system (zustand), bottom Sheet, RatingStars, inline icons,
  SectionHeader, ScoreRing, gold/ambient tokens, job progress line.
- Bottom nav icons + fixed top border; scoped query invalidations in shell.

## [0.2.2] - 2026-12-14

### Fixed (Phase A data layer, awaiting phone acceptance)
- Duplicate TMDB matches merge into one title instead of staying pending.
- Network failures stay pending (not permanent not_found); Fetch posters
  retries not-found and repairs missing posters.
- Year written on match; parsed_title stops rescan duplicates; removing a
  library prunes ghost titles; list filters fixed (unwatched, unmatched,
  favorite, escaped search); matcher accepts subset titles.

## [0.2.1] - 2026-12-14

### Fixed
- Metadata enrich aborted on duplicate TMDB match (UNIQUE kind+tmdb_id),
  leaving movies unmatched. Per-title errors now skip and continue.

## [0.2.0] - 2026-12-14

### Fixed
- Crash on Fetch posters: reqwest 0.13 platform verifier panics on
  Android. Use preconfigured rustls with bundled webpki-roots.

## [0.1.10] - 2026-12-14

### Fixed
- Android scan never fetched TMDB metadata (no posters): enrich now
  runs after Android scans too, plus Settings "Fetch posters" button.
- Android Rescan used desktop filesystem scan on content:// URI;
  now re-lists via SAF.
- TMDB search normalizes hyphens (Alien-Earth searched as Alien Earth).
- Details UI: no empty backdrop block, buttons wrap, 44px targets.

## [0.1.9] - 2026-12-13

### Added
- Step 5: docs/STATUS.md honest M0-M10 done/partial/missing checklist.

## [0.1.8] - 2026-12-13

### Changed
- Step 4 group 6: single exported `api` object composed of internal
  section objects in one module (not split into files). ts-rs/specta not adopted:
  few types, would add a build step for little gain.
- Checks: Inter is system fallback (not bundled WOFF2 — deliberate,
  saves size); React.lazy done in 0.1.7; cargo tree -d shows only
  transitive duplicates from Tauri, nothing to fix.

## [0.1.7] - 2026-12-13

### Added
- Step 4 group 5: playback errors shown as toast (no longer
  swallowed), live playback-progress events, React.lazy per page.

## [0.1.6] - 2026-12-13

### Added
- Step 4 group 4: Collections rename and reorder (←/→ per title).

## [0.1.5] - 2026-12-13

### Added
- Step 4 group 3: Library filters (genre, year range, watched,
  personal rating, unmatched), sort by personal rating, phone layout
  (full-width controls, 44px targets, 3-column grid on phones).

## [0.1.4] - 2026-12-12

### Added
- Step 4 group 2: Settings — Test connection, TMDB language field,
  Linux player path field, per-library Remove button.

## [0.1.3] - 2026-12-12

### Fixed
- Step 4 group 1: safe-area insets (titles no longer under the status
  bar), Settings sections restructured as siblings (About spacing).

## [0.1.2] - 2026-12-12

### Changed
- Step 2 accepted on device (plays via system chooser, watched prompt).
- Step 3: R8 + shrinkResources enabled in CI for release, keep rules
  copied into the generated project, arm64-v8a only.

## [0.1.1] - 2026-12-12

### Added
- Step 1 (real M8, accepted on device 2026-12-12: 12 movies, 34 series,
  409 episodes scanned): Kotlin SAF plugin pickFolder/listVideos,
  AndroidSource wired into scanning, Choose folder button on Android.
- Step 2 (real M9): plugin `play` (ACTION_VIEW, grant-read, optional
  player package, resume extras), Play/Resume on Android, fallback
  "Mark as watched?" prompt after returning from the player.
  Per-player progress return still unverified.

## [0.1.0] - 2026-12-11

### Added
- M10: release documentation (AppImage, signed APK, GitHub Release),
  final size report. Desktop feature set complete; Android project
  generation still pending a JDK/Android SDK machine.

## [0.0.10] - 2026-12-10

### Added
- M9 (foundation): Android playback intent spec in core (ACTION_VIEW,
  grant-read, chosen player package, resume ms), Android player picker in
  Settings. Per-player progress extras remain unverified until device tests.

## [0.0.9] - 2026-12-10

### Added
- M8 (foundation only, NOT complete): AndroidSource in core, mobile
  bottom-nav layout, docs/ANDROID.md, R8 keep rules file (not yet applied).
  No Kotlin plugin, no folder picking, no Android scan at this version.

## [0.0.8] - 2026-12-10

### Added
- M7: library stats + image-cache management in Settings, "/" keyboard
  shortcut for Library search, AppImage bundle config, Arch PKGBUILD,
  docs/SIZE.md size report.

## [0.0.7] - 2026-12-10

### Added
- M6: Linux mpv playback with JSON IPC progress tracking, resume,
  watched rules, Continue Watching (in-progress + next episode).

## [0.0.6] - 2026-12-10

### Added
- M5: Details page (backdrop, cast, rating, notes, favorite, episodes),
  collections CRUD, watched toggles, Fix match dialog.

## [0.0.5] - 2026-12-10

### Added
- M4: Tauri commands (libraries, scan, titles, settings), asset-protocol
  image serving, Home/Library/Settings UI with virtualised grid.

## [0.0.4] - 2026-12-09

### Added
- M3: TMDB client (search/details/seasons, 429 backoff, proxy),
  matcher, image cache, background metadata job, scan_and_match example.

## [0.0.3] - 2026-12-09

### Added
- M2: SQLite schema + migrations, FileSource/FsSource scanner,
  incremental indexer with missing-file handling and tests.

## [0.0.2] - 2026-12-09

### Added
- M1: filename parser (movie/episode, SxxExx, 1x02, season folders,
  year-in-title cases) with 30 tests; core error type.

## [0.0.1] - 2026-12-09

### Added
- M0 bootstrap: Cargo workspace (`mmovie-core` + Tauri v2 shell),
  React + TypeScript + Vite + Tailwind UI showing "mmovie",
  CI workflow, architecture docs.
