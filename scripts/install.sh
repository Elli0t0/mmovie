#!/usr/bin/env bash
# mmovie installer for Linux (x86_64).
#
#   bash <(curl -fsSL https://raw.githubusercontent.com/Elli0t0/mmovie/main/scripts/install.sh)
#
# Downloads the latest AppImage from GitHub releases, installs it to
# ~/.local/bin/mmovie.AppImage and creates a desktop entry.
# Re-run any time to update to the latest release. No root needed.
set -euo pipefail

REPO="Elli0t0/mmovie"
INSTALL_DIR="${HOME}/.local/bin"
APPIMAGE="${INSTALL_DIR}/mmovie.AppImage"
DESKTOP_DIR="${HOME}/.local/share/applications"
ICON_DIR="${HOME}/.local/share/icons/hicolor/512x512/apps"

die() { printf 'error: %s\n' "$*" >&2; exit 1; }

command -v curl >/dev/null 2>&1 || die "curl is required but not installed"

case "$(uname -m)" in
  x86_64|amd64) ;;
  *) die "only x86_64 is supported (this machine is $(uname -m))" ;;
esac

# --- FUSE check (AppImages need it; warn only, install still proceeds) ---
if [ ! -e /dev/fuse ] && ! command -v fusermount >/dev/null 2>&1 \
   && ! command -v fusermount3 >/dev/null 2>&1; then
  printf 'warning: FUSE not found; the AppImage may not start.\n' >&2
  printf '  Arch:   sudo pacman -S fuse2\n' >&2
  printf '  Debian/Ubuntu: sudo apt install libfuse2\n' >&2
  printf '  Fedora: sudo dnf install fuse-libs\n' >&2
fi

# --- Find latest release AppImage asset ---
printf 'Finding latest mmovie release...\n'
api_json="$(curl -fsSL "https://api.github.com/repos/${REPO}/releases/latest")" \
  || die "could not reach GitHub API"

tag="$(printf '%s' "$api_json" \
  | grep -o '"tag_name"[[:space:]]*:[[:space:]]*"[^"]*"' | head -n1 \
  | sed 's/.*"\([^"]*\)"$/\1/')"
url="$(printf '%s' "$api_json" \
  | grep -o '"browser_download_url"[[:space:]]*:[[:space:]]*"[^"]*\.AppImage"' | head -n1 \
  | sed 's/.*"\([^"]*\)"$/\1/')"

[ -n "$url" ] || die "no .AppImage asset in the latest release"
printf 'Latest release: %s\n' "${tag:-unknown}"

# --- Download (to a temp file, then move into place) ---
mkdir -p "$INSTALL_DIR" "$DESKTOP_DIR"
tmp="$(mktemp "${INSTALL_DIR}/.mmovie.AppImage.XXXXXX")"
trap 'rm -f "$tmp"' EXIT

printf 'Downloading %s...\n' "$(basename "$url")"
curl -fL --progress-bar -o "$tmp" "$url" || die "download failed"
chmod +x "$tmp"
mv -f "$tmp" "$APPIMAGE"
trap - EXIT

# --- Icon (best effort; app still works without it) ---
mkdir -p "$ICON_DIR"
curl -fsSL -o "${ICON_DIR}/mmovie.png" \
  "https://raw.githubusercontent.com/${REPO}/main/src-tauri/icons/icon.png" \
  || rm -f "${ICON_DIR}/mmovie.png"

# --- Desktop entry ---
cat > "${DESKTOP_DIR}/mmovie.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=mmovie
Comment=Local-first movie and TV library
Exec=${APPIMAGE}
Icon=mmovie
Terminal=false
Categories=AudioVideo;Video;
EOF
chmod +x "${DESKTOP_DIR}/mmovie.desktop"

if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$DESKTOP_DIR" >/dev/null 2>&1 || true
fi

printf '\nDone. mmovie %s installed to %s\n' "${tag:-}" "$APPIMAGE"
printf 'Launch it from your app menu, or run: %s\n' "$APPIMAGE"
printf 'Re-run this script any time to update.\n'
