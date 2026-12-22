#!/usr/bin/env bash
# Packs a finished Windows build (`cargo build --release -p kasana -p kasana-setup`) into the files
# of a release: the installer, the portable zip and SHA256SUMS, which the updater checks its
# download against. Runs in Git Bash.
set -euo pipefail

if [ "$#" -ne 2 ]; then
  echo "usage: $0 <folder of the build> <folder for the files>" >&2
  exit 1
fi

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
BUILD="$1"
OUT="$2"
ZIP="Kasana-$("$ROOT/scripts/version.sh")-windows-x64.zip"

STAGE="$(mktemp -d)"
trap 'rm -rf "$STAGE"' EXIT
mkdir -p "$OUT"
rm -f "$OUT/Kasana-Setup.exe" "$OUT/$ZIP" "$OUT/SHA256SUMS"

"$ROOT/scripts/install-licenses.sh" "$STAGE/licenses"
"$BUILD/kasana-setup.exe" --pack "$(cygpath -w "$BUILD/kasana.exe")" "$(cygpath -w "$STAGE")" \
  "$(cygpath -w "$OUT/Kasana-Setup.exe")"

cp "$BUILD/kasana.exe" "$STAGE/"
SOURCE="$(cygpath -w "$STAGE")" TARGET="$(cygpath -w "$OUT/$ZIP")" \
  powershell -NoProfile -Command \
  'Compress-Archive -Path (Join-Path $env:SOURCE "*") -DestinationPath $env:TARGET'

cd "$OUT"
sha256sum -t Kasana-Setup.exe "$ZIP" | sed 's/ \*/  /' > SHA256SUMS
cat SHA256SUMS
