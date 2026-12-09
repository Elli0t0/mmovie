#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
check() {
  got=$(scripts/bump-version.sh --print-next "$1")
  [ "$got" = "$2" ] || { echo "FAIL: $1 -> $got (want $2)"; exit 1; }
  echo "ok: $1 -> $2"
}
check 0.0.5 0.0.6
check 0.0.10 0.1.0
check 0.1.10 0.2.0
