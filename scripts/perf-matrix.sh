#!/usr/bin/env bash
# Phase 0: measure Arch scroll lag per WebKitGTK GPU mode.
# Usage: scripts/perf-matrix.sh [path-to-mmovie-binary-or-AppImage]
# Default binary: mmovie on PATH, else ./target/release/mmovie.
set -u
BIN="${1:-}"
if [ -z "$BIN" ]; then
  if command -v mmovie >/dev/null 2>&1; then BIN=mmovie;
  elif [ -x ./target/release/mmovie ]; then BIN=./target/release/mmovie;
  else echo "usage: $0 <mmovie binary or AppImage>" >&2; exit 1; fi
fi
for mode in nodmabuf default x11; do
  echo
  echo "=== MMOVIE_GPU=$mode ==="
  echo "1. App opens with the perf meter (bottom-right)."
  echo "2. Open Library, scroll the whole grid steadily for 10 s."
  echo "3. Note fps avg + worst ms, and whether the window was blank."
  echo "4. Close the app to continue to the next mode."
  echo "Record results in docs/QA.md (Phase 0 perf matrix)."
  MMOVIE_GPU="$mode" MMOVIE_PERF=1 "$BIN" || true
done
echo
echo "Done. Fill in the Phase 0 table in docs/QA.md."
