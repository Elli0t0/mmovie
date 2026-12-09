# mmovie

A personal, local-first, offline-first library for movies and TV series
stored on your own device. No server, no sync, no accounts.

mmovie scans your folders, parses file names, fetches metadata and posters
from TMDB once, caches them on disk, then works fully offline. It has no
built-in player: Play launches an external player (mpv on Linux, an
installed player app on Android) and tracks progress where the player
allows it.

Status: early development (M0 bootstrap). Linux (Arch) first, Android next.
Windows/macOS/iOS are non-goals.

## Development (Arch Linux)

Prerequisites:

```bash
sudo pacman -S --needed webkit2gtk-4.1 base-devel curl wget file openssl \
  appmenu-gtk-module libappindicator-gtk3 librsvg xdotool mpv nodejs npm
# Rust via rustup: https://rustup.rs
```

Run:

```bash
npm install          # Tauri CLI (root)
npm --prefix ui install
npm run tauri dev
```

Build:

```bash
npm run tauri build
```

### Troubleshooting

Blank/black window on Wayland with some GPU drivers:

```bash
WEBKIT_DISABLE_DMABUF_RENDERER=1 npm run tauri dev
```

## Layout

- `crates/mmovie-core/` - pure Rust core (parser, scanner, DB, TMDB, player)
- `src-tauri/` - thin Tauri v2 shell (commands only)
- `ui/` - React + TypeScript frontend
- `docs/` - architecture, database, Android notes

## Attribution

This product uses the TMDB API but is not endorsed or certified by TMDB.

## License

MIT. See [LICENSE](LICENSE).
