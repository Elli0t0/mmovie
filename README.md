# mmovie

A personal, local-first, offline-first library for movies and TV series
stored on your own device. No server, no sync, no accounts.

mmovie scans your folders, parses file names, fetches metadata and posters
from TMDB once, caches them on disk, then works fully offline. It has no
built-in player: Play launches an external player (mpv on Linux, an
installed player app on Android) and tracks progress where the player
allows it.

Status: 0.1.0. Linux (Arch) released, Android in progress.
Windows/macOS/iOS are non-goals.

## Install (Linux)

One line — downloads the latest AppImage, installs it to
`~/.local/bin/mmovie.AppImage` and adds a desktop entry (no root).
Re-run it any time to update:

```bash
bash <(curl -fsSL https://raw.githubusercontent.com/Elli0t0/mmovie/main/scripts/install.sh)
```

### Arch Linux (build from source)

```bash
git clone https://github.com/Elli0t0/mmovie.git
cd mmovie/packaging/arch
makepkg -si
```

This builds from source and installs with pacman, using the system
`webkit2gtk-4.1`, `gtk3` and `mpv` packages. Update later with
`git pull` in the clone and `makepkg -si` again.

Manual AppImage install: download the AppImage from the
[latest release](https://github.com/Elli0t0/mmovie/releases/latest),
then:

```bash
chmod +x mmovie_*_amd64.AppImage
./mmovie_*_amd64.AppImage
```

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
