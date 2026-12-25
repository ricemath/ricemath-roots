#!/usr/bin/env bash
# Copyright (c) 2026 Kevin J. Rice
# Install the pyrmathroots source package in a new virtual environment with no built C library,
# check that the ctypes layer loads the pyo3 module file, then replay the catalog on it.
# Usage: sdist_install_check.sh <folder with the .tar.gz> <results file> [catalog library]
# The catalog library only gives the replay test its callbacks. It is set after the install and
# after the ctypes check, and never reaches the package.
set -euo pipefail

[ "$#" -ge 2 ] || { echo "usage: $0 <sdist folder> <results file> [catalog library]" >&2; exit 2; }
ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
SDIST_DIR=$(cd "$1" && pwd)
RESULTS=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
CATALOG_LIB=""
if [ "$#" -ge 3 ]; then CATALOG_LIB=$(cd "$(dirname "$3")" && pwd)/$(basename "$3"); fi

shopt -s nullglob
archives=("$SDIST_DIR"/pyrmathroots-*.tar.gz)
[ "${#archives[@]}" -eq 1 ] || { echo "ERROR: expected one pyrmathroots-*.tar.gz in $SDIST_DIR" >&2; exit 1; }
ARCHIVE=${archives[0]}

WORK=$(mktemp -d "${TMPDIR:-/tmp}/sdist-check.XXXXXX")
trap 'rm -rf "$WORK"' EXIT
unset RICEMATH_ROOTS_LIB PYTHONPATH PYRMATHROOTS_BACKEND
export PYTHONDONTWRITEBYTECODE=1

python3 -m venv --system-site-packages "$WORK/venv"
PY="$WORK/venv/bin/python"
[ -x "$PY" ] || PY="$WORK/venv/Scripts/python.exe"

if "$PY" -c 'import maturin' 2>/dev/null; then
  "$PY" -m pip install -q --no-deps --no-build-isolation "$ARCHIVE"
else
  # maturin is only a program: unpack, build a wheel offline in the unpacked tree, install it.
  mkdir -p "$WORK/unpacked" "$WORK/wheels"
  tar -xzf "$ARCHIVE" -C "$WORK/unpacked"
  (cd "$WORK/unpacked"/pyrmathroots-* && maturin build --release --offline -i "$PY" -o "$WORK/wheels")
  "$PY" -m pip install -q --no-deps "$WORK"/wheels/pyrmathroots-*.whl
fi

cd "$WORK"
"$PY" -I - <<'PY'
import importlib.util
import sys
from pathlib import Path

spec = importlib.util.find_spec("pyrmathroots")
package = Path(spec.origin).parent
if (package / "_lib").exists():
    sys.exit(f"ERROR: {package / '_lib'} exists in the install")
PY

# The ctypes layer must have loaded the module file, with no environment variable and no _lib/.
"$PY" - <<'PY'
import importlib.util
import os

import pyrmathroots._native as native

origin = importlib.util.find_spec("pyrmathroots._native_pyo3").origin
loaded = os.path.realpath(native.LIB._name)
assert loaded == os.path.realpath(origin), f"ctypes layer loaded {loaded}, not {origin}"
assert native.LIB.rm_roots_version() is not None
print("ctypes layer loaded the module file:", origin)
PY

if [ -z "$CATALOG_LIB" ]; then
  echo "sdist install ok; no catalog library given, replay skipped" >&2
  exit 0
fi
"$PY" "$ROOT/python/tests/wheel_replay.py" "$ROOT" "$RESULTS" "$CATALOG_LIB"
echo "sdist install and replay ok"
