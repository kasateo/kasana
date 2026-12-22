#!/usr/bin/env bash
# Prints what CHANGELOG.md says about one version.
set -euo pipefail

if [ "$#" -ne 1 ]; then
  echo "usage: $0 <version>" >&2
  exit 1
fi

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
NOTES="$(awk -v heading="## $1" '
  /^## / { if (on) exit; if ($0 == heading || index($0, heading " ") == 1) { on = 1; next } }
  on
' "$ROOT/CHANGELOG.md")"
echo "${NOTES:-Kasana $1}"
