#!/usr/bin/env bash
# Custom version scheme: MAJOR.MINOR.PATCH, PATCH runs 0-10.
# After X.Y.10 the next version is X.(Y+1).0.
#
# Usage:
#   scripts/bump-version.sh --print-next 0.0.10   # prints 0.1.0
#   scripts/bump-version.sh                       # bumps all version files
set -euo pipefail

next_version() {
  local v="$1" major minor patch
  IFS=. read -r major minor patch <<<"$v"
  if [ "$patch" -ge 10 ]; then
    minor=$((minor + 1)); patch=0
  else
    patch=$((patch + 1))
  fi
  echo "$major.$minor.$patch"
}

if [ "${1:-}" = "--print-next" ]; then
  next_version "$2"
  exit 0
fi

cd "$(dirname "$0")/.."
current=$(grep -m1 '^version = ' Cargo.toml | sed 's/version = "\(.*\)"/\1/')
next=${1:-$(next_version "$current")}
echo "Bumping $current -> $next"
sed -i "s/^version = \"$current\"/version = \"$next\"/" Cargo.toml
sed -i "s/\"version\": \"$current\"/\"version\": \"$next\"/" \
  src-tauri/tauri.conf.json ui/package.json package.json
sed -i "s/^pkgver=.*/pkgver=$next/" packaging/arch/PKGBUILD
echo "Now add a CHANGELOG.md entry for $next and tag v$next."
