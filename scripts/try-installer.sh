#!/usr/bin/env bash
# Installs, updates and removes Kasana in a folder of its own, without touching the registry or the
# shortcuts, and fails when anything is missing or left over. Runs in Git Bash.
set -euo pipefail

if [ "$#" -ne 1 ]; then
  echo "usage: $0 <Kasana-Setup.exe>" >&2
  exit 1
fi

SETUP="$1"
ROOT="$(mktemp -d)"
trap 'rm -rf "$ROOT"' EXIT
PLACE="$ROOT/Kasana"
QUIET=(--silent --no-register --no-shortcuts "--dir=$(cygpath -w "$PLACE")")

whole() {
  for file in kasana.exe uninstall.exe files.txt licenses/LICENSE; do
    [ -s "$PLACE/$file" ] || { echo "$1: $file is missing" >&2; exit 1; }
  done
  [ ! -e "$PLACE/.new" ] && [ ! -e "$PLACE/.old.exe" ] || { echo "$1: leftovers" >&2; exit 1; }
}

"$SETUP" "${QUIET[@]}"
whole install
sum="$(sha256sum < "$PLACE/kasana.exe")"

echo old > "$PLACE/kasana.exe"
"$SETUP" --update "${QUIET[@]}"
whole update
[ "$sum" = "$(sha256sum < "$PLACE/kasana.exe")" ] || { echo "update: the old file stayed" >&2; exit 1; }

"$PLACE/uninstall.exe" --uninstall --silent
# the uninstaller deletes itself a moment after it has ended
for ((i = 0; i < 40; i++)); do
  [ -e "$PLACE" ] || break
  sleep 0.5
done
[ ! -e "$PLACE" ] || { echo "uninstall: left behind" >&2; ls -R "$PLACE" >&2; exit 1; }
echo "installs, updates and removes"
