#!/usr/bin/env bash
# The download: one folder people unpack and run - the program, its README,
# the licences - as a zip on Windows (Git Bash on the runner) or a tar.gz on
# Linux. Everything it saves goes in data/ beside it.
#
#   dist/sc-mining-overlay/
#   dist/sc-mining-overlay-<version or commit>-<os>-x86_64.(zip|tar.gz)
#
# Run from the repository root after
#   cargo build --release --locked -p sc-mining-overlay
# and, for the licences, cargo about generate (licenses/third-party.html).
set -euo pipefail
cd "$(dirname "$0")/.."

commit=$(git rev-parse --short HEAD)
# A release is named by its version (v0.2.0: SCMO_PACKAGE_LABEL, or the tag
# it is built from), any other build by its commit.
label=$commit
case "${GITHUB_REF_NAME:-}" in v[0-9]*) label=$GITHUB_REF_NAME ;; esac
label=${SCMO_PACKAGE_LABEL:-$label}
out=dist/sc-mining-overlay
rm -rf dist
mkdir -p "$out/licenses"
if [ -f target/release/sc-mining-overlay.exe ]; then
  os=windows
  cp target/release/sc-mining-overlay.exe "$out/"
  # Notepad and double-clicking both want CRLF.
  sed "s/@COMMIT@/$label, commit $commit/" packaging/README.txt | sed 's/$/\r/' >"$out/README.txt"
  sed 's/$/\r/' LICENSE >"$out/LICENSE.txt"
else
  os=linux
  install -m 755 target/release/sc-mining-overlay "$out/"
  sed "s/@COMMIT@/$label, commit $commit/" packaging/README.txt >"$out/README.txt"
  cp LICENSE "$out/LICENSE.txt"
fi
if [ -f dist-licenses.html ]; then cp dist-licenses.html "$out/licenses/third-party.html"; fi

if [ "$os" = windows ]; then
  archive="sc-mining-overlay-$label-windows-x86_64.zip"
  (cd dist && 7z a -tzip -bso0 "$archive" sc-mining-overlay)
else
  archive="sc-mining-overlay-$label-linux-x86_64.tar.gz"
  tar -czf "dist/$archive" -C dist sc-mining-overlay
fi
echo "dist/$archive"
