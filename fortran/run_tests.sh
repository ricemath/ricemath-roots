#!/bin/bash
# Builds the Fortran module and runs its tests against the C library in target/release.
# Build the C library first: cargo build --release -p ricemath-roots-capi
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
lib="$here/../target/release"
[ -f "$lib/libricemath_roots_capi.a" ] || { echo "ERROR: build the C library first" >&2; exit 1; }
PATH="$PATH:$HOME/.local/rlang/bin"
cd "$here"
export FPM_FFLAGS="-Wall -Wextra -Werror -std=f2018 -fcheck=all"
export FPM_LDFLAGS="-L$lib -Wl,-rpath,$lib"
fpm test
# The program of fortran/README.md "## Example" must compile, run and print the output it shows.
bash "$here/test/readme_example.sh" "$here/README.md" "$lib"
