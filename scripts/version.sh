#!/usr/bin/env bash
# Prints the version of Kasana that Cargo.toml names.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
VERSION="$(awk -F'"' '
  /^\[/ { on = ($0 ~ /^\[workspace\.package\]/) }
  on && /^version *=/ { print $2; exit }
' "$ROOT/Cargo.toml")"

if [[ ! "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  echo "no version in Cargo.toml" >&2
  exit 1
fi
echo "$VERSION"
