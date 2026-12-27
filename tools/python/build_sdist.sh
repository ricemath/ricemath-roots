#!/usr/bin/env bash
# Copyright (c) 2026 Kevin J. Rice
# Build the pyrmathroots source package into OUT_FOLDER with maturin.
# maturin takes LICENSE-MIT, LICENSE-APACHE and NOTICE from the root crate and stops when python/
# has copies of them ("File .../LICENSE-MIT was already added"). So this script moves those copies
# out of python/ before the build and puts them back on exit, also after a failure.
# Usage: build_sdist.sh OUT_FOLDER     (MATURIN overrides the maturin command)
set -euo pipefail

[ "$#" -eq 1 ] || { echo "usage: $0 OUT_FOLDER" >&2; exit 2; }
ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
PKG="$ROOT/python"
mkdir -p "$1"
OUT=$(cd "$1" && pwd)
HOLD=$(mktemp -d "${TMPDIR:-/tmp}/sdist-licences.XXXXXX")
MOVED=()

restore() {
  local f
  for f in ${MOVED[@]+"${MOVED[@]}"}; do
    mv -f "$HOLD/$f" "$PKG/$f"
  done
  rmdir "$HOLD" 2>/dev/null || true
}
trap restore EXIT

for f in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [ -e "$PKG/$f" ]; then
    mv "$PKG/$f" "$HOLD/$f"
    MOVED+=("$f")
  fi
done

cd "$PKG"
${MATURIN:-maturin} sdist --out "$OUT"
