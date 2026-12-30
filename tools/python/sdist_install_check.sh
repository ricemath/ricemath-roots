#!/usr/bin/env bash
# Copyright (c) 2026 Kevin J. Rice
# Install (with no network and an empty CARGO_HOME) the pyrmathroots source package in a new virtual environment with no built C library,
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

# Second proof: no network and no cargo cache. CARGO_HOME is an empty folder outside the repository,
# CARGO_NET_OFFLINE is true, and the PATH holds only rustc, cargo, maturin (links to them), the C
# linker cc that rustc calls, and the virtual environment. The vendored sources in the package must
# be enough: the install fails when cargo asks for a registry.
EMPTY_HOME="$WORK/empty-cargo-home"
TOOLS="$WORK/tools-bin"
mkdir -p "$EMPTY_HOME" "$TOOLS"
for tool in rustc cargo maturin cc; do
  found=$(command -v "$tool") || { echo "ERROR: $tool is not on the PATH" >&2; exit 1; }
  ln -s "$found" "$TOOLS/$tool"
done
RUSTUP_HOME=${RUSTUP_HOME:-$HOME/.rustup}
INSTALL_LOG="$WORK/install.log"
run_clean() {
  env -i HOME="$HOME" RUSTUP_HOME="$RUSTUP_HOME" CARGO_HOME="$EMPTY_HOME" CARGO_NET_OFFLINE=true \
    PYTHONDONTWRITEBYTECODE=1 PATH="$WORK/venv/bin:$TOOLS" "$@"
}
if "$PY" -c 'import maturin' 2>/dev/null; then
  run_clean "$PY" -m pip install --no-index --no-deps --no-build-isolation "$ARCHIVE" >"$INSTALL_LOG" 2>&1 || FAILED=1
else
  # maturin is only a program here: unpack, build a wheel in the unpacked tree, install it.
  mkdir -p "$WORK/unpacked" "$WORK/wheels"
  tar -xzf "$ARCHIVE" -C "$WORK/unpacked"
  (cd "$WORK/unpacked"/pyrmathroots-* && run_clean maturin build --release --offline -i "$PY" -o "$WORK/wheels") >"$INSTALL_LOG" 2>&1 \
    && run_clean "$PY" -m pip install --no-index --no-deps "$WORK"/wheels/pyrmathroots-*.whl >>"$INSTALL_LOG" 2>&1 || FAILED=1
fi
if [ "${FAILED:-0}" = 1 ]; then
  cat "$INSTALL_LOG" >&2
  echo "ERROR: the install of the source package failed with an empty CARGO_HOME and no network" >&2
  exit 1
fi
if grep -Eq 'Updating crates.io|Downloading crates|Downloaded [0-9]+ crate|registry' "$INSTALL_LOG"; then
  cat "$INSTALL_LOG" >&2
  echo "ERROR: cargo asked for a registry during the install" >&2
  exit 1
fi
if [ -d "$EMPTY_HOME/registry/cache" ] && [ -n "$(ls -A "$EMPTY_HOME/registry/cache")" ]; then echo "ERROR: cargo downloaded crates" >&2; exit 1; fi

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
