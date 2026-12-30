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

# Vendor the crates the build needs, add .cargo/config.toml, and pack the archive again with fixed
# order and times, so two runs give the same file. The licence texts of the vendored crates stay in
# their folders; VENDORED-CRATES.txt lists the names (the compiled-in texts are in NOTICE, see
# tools/third_party_notices.py).
OFFLINE=()
[ "${CARGO_NET_OFFLINE:-}" = "false" ] || OFFLINE=(--offline)
shopt -s nullglob
archives=("$OUT"/pyrmathroots-*.tar.gz)
[ "${#archives[@]}" -eq 1 ] || { echo "ERROR: expected one pyrmathroots-*.tar.gz in $OUT" >&2; exit 1; }
ARCHIVE=${archives[0]}
TREE=$(mktemp -d "${TMPDIR:-/tmp}/sdist-tree.XXXXXX")
trap 'restore; rm -rf "$TREE"' EXIT
tar -xzf "$ARCHIVE" -C "$TREE"
TOP=$(basename "$ARCHIVE" .tar.gz)
[ -f "$TREE/$TOP/python/pyo3/Cargo.lock" ] || { echo "ERROR: no python/pyo3/Cargo.lock in the archive" >&2; exit 1; }
(cd "$TREE/$TOP" && cargo vendor --locked ${OFFLINE[@]+"${OFFLINE[@]}"} --versioned-dirs \
  --manifest-path python/pyo3/Cargo.toml cargo-vendor >/dev/null)
mkdir -p "$TREE/$TOP/.cargo"
cat > "$TREE/$TOP/.cargo/config.toml" <<'CFG'
# cargo finds this file when pip builds the unpacked package: the folder is the package root.
[source.crates-io]
replace-with = "vendored-sources"

[source.vendored-sources]
directory = "cargo-vendor"
CFG
(cd "$TREE/$TOP/cargo-vendor" && ls -1 | LC_ALL=C sort) > "$TREE/$TOP/VENDORED-CRATES.txt"

MAX=$((20 * 1024 * 1024))
python3 -I - "$TREE" "$TOP" "$ARCHIVE" "$MAX" <<'PY'
import gzip, io, os, sys, tarfile
from pathlib import Path

tree, top, archive, limit = Path(sys.argv[1]), sys.argv[2], Path(sys.argv[3]), int(sys.argv[4])
root = tree / top
paths = sorted([root] + [p for p in root.rglob("*")], key=lambda p: p.relative_to(tree).as_posix())
buf = io.BytesIO()
with gzip.GzipFile(filename="", mode="wb", fileobj=buf, mtime=0, compresslevel=9) as gz:
    with tarfile.open(fileobj=gz, mode="w", format=tarfile.PAX_FORMAT) as tar:
        for p in paths:
            info = tar.gettarinfo(str(p), arcname=p.relative_to(tree).as_posix())
            info.mtime = 0
            info.uid = info.gid = 0
            info.uname = info.gname = ""
            info.pax_headers = {}
            if info.isdir():
                info.mode = 0o755
            elif info.isreg():
                info.mode = 0o755 if info.mode & 0o111 else 0o644
            if info.isreg():
                with open(p, "rb") as f:
                    tar.addfile(info, f)
            else:
                tar.addfile(info)
data = buf.getvalue()
if len(data) > limit:
    sizes = {}
    for d in (root / "cargo-vendor").iterdir():
        sizes[d.name] = sum(f.stat().st_size for f in d.rglob("*") if f.is_file())
    big = max(sizes, key=sizes.get)
    sys.exit(f"ERROR: source package is {len(data)} bytes, over {limit}; largest crate: {big} ({sizes[big]} bytes)")
archive.write_bytes(data)
PY
