# QA checklist (phone)

Report each item ✅ / ❌, screenshot for anything visual.

1. Settings → Remove both folders → Library empty (no ghost cards).
2. Choose folder (Movies)/(Series) → names like "Movies" / "Internal storage › Movies", not content://…
3. Progress line + "Scanning…" visible; toast "Matched N · M not found".
4. Fetch posters VPN off → TMDB unreachable toast, titles stay pending; VPN on → match.
5. Library first screen ≥2 full rows, no blank gap.
6. Open title → Back → same filters + scroll position.
7. Invincible once; Jessica Jones poster; series show year.
8. Unwatched shows never-played; Unmatched only pending/not-found.
9. Details back button; stars one row, tap again clears; Resume, season chips, aligned episodes.
10. Wrong match changeable even when matched.
11. Collections empty state, create, add from Details, rename sheet, delete confirm.
12. Home Continue/Recent/Favorites; continue card plays on Android.
13. Bottom nav icons + top border; toasts above it.

## Desktop (Arch) mpv test
1. Add folder via Choose folder. 2. Play a movie (mpv opens).
3. Pause, seek, close mpv. 4. Reopen title → Resume offered.
5. Home Continue Watching shows it.

## Phase 0 perf matrix (Arch, owner to fill)

Run `scripts/perf-matrix.sh`, scroll Library 10 s per mode, record:

| mode | fps avg | worst ms | blank window y/n |
|---|---|---|---|
| nodmabuf (current default) | | | |
| default | | | |
| x11 | | | |

Do not change the `MMOVIE_GPU` default until these numbers exist.
Seed a big library for scroll tests with `scripts/seed-fake-library.sh`
(back up the DB first).

## Step 6 owner acceptance (Arch + phone)
- [ ] Arch: Library scroll with `?perf=1`: fps / worst-frame numbers for `nodmabuf`, `default`, `x11` (table above).
- [ ] Posters never blank-then-pop while scrolling; images appear with the card.
- [ ] Details on 1920px uses the full width (two columns); back button does not touch the sidebar.
- [ ] Home hero: Play button is normal-sized on desktop; mosaic has no empty tiles.
- [ ] Android: action row fits at 360–412px; Diary empty text has margins; nav labels aligned.
- [ ] "Clarksons Farm" matches after upgrade (one-shot rematch on first enrich with token); junk/personal items can be hidden (Details / Library unmatched ⋯) and restored (Settings → Data).
- [ ] Series show their year (Alien: Earth, Shrinking, Bodies, Daredevil) after Fetch posters.
- [ ] APK size reported in `docs/SIZE.md` (font + thumbs impact).

## Step 7 owner acceptance (phone + Arch)
- [ ] Random pick: Play / Details / Reroll fully visible on the phone, above the nav.
- [ ] Details: no hard line under the backdrop; page colour is the same neutral dark for every title.
- [ ] Details: scrolling shows a solid top bar with back arrow + title; nothing floats over text.
- [ ] Play button is the same gold on every title.
- [ ] Settings: Save bar appears only after editing, never covers a field.
- [ ] Nav labels on one line (all five at the same height).
- [ ] Library shows 3 columns on the phone; years visible for Alien: Earth, Bodies, Black Rabbit, Daredevil (Diagnostics `year_null = 0`).
- [ ] Only one rating group on Details (no ring + two chips).
- [ ] Poster colour glow: Off by default; Subtle adds only a soft top glow on Details.
- [ ] Arch: perf-matrix numbers reported (separate from this step).

## Step 8 owner acceptance (phone)
- [ ] Series with Specials: Play shows S01E01, not S00E01; Specials last in season select.
- [ ] Mark all watched on S1 keeps S1 open; button flips to "Mark all unwatched".
- [ ] Home Continue after marking S1 shows S2E1 (not a watched episode).
- [ ] Diary: no 20-row burst after Mark all; tap ✓ twice quickly → no duplicate row.
- [ ] Episode rows show stills within ~2s on Wi-Fi; number tiles offline / with Episode thumbnails Off.
- [ ] Up next row highlighted and matches the Home Continue item.
- [ ] 10+ seasons usable via the select; no horizontal overflow at 360px.
- [ ] Bookmark button toggles watchlist sheet; Back from a deep link lands on Home.
