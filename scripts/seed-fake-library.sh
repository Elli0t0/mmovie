#!/usr/bin/env bash
# Seed 3000 fake titles for scroll-perf testing (Phase 1 gate).
# Usage: scripts/seed-fake-library.sh [db-path] [count]
# Default DB: the Arch app data DB. BACK IT UP FIRST (or copy it and
# point MMOVIE at the copy) — this writes fake rows into the DB.
set -eu
DB="${1:-$HOME/.local/share/io.github.elli0t0.mmovie/mmovie.db}"
COUNT="${2:-3000}"
echo "Seeding $COUNT fake titles into $DB"
echo "Ctrl-C now if that is your real library and you have no backup."
sleep 3
cargo run -p mmovie-core --example seed_fake_library -- "$DB" "$COUNT"
