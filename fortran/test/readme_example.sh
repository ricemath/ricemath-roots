#!/bin/bash
# Takes the program of the "## Example" section of fortran/README.md, compiles it with gfortran
# against the C library, runs it and compares its output with the output block below it.
# Usage: readme_example.sh <path to README.md> <directory of libricemath_roots_capi.a>
# Fails when the program does not compile, stops, or prints something else.
set -euo pipefail
readme="$1"
lib="$2"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
src="$(cd "$(dirname "$0")/.." && pwd)/src/ricemath_roots.f90"

# State machine over the README: 0 before "## Example", 1 in the section, 2 in the program,
# 3 between the program and the output block, 4 in the output block, 5 after it.
awk -v prog="$tmp/roots_demo.f90" -v expected="$tmp/expected.txt" '
  state == 0 && /^## Example/ { state = 1; next }
  state == 1 && /^```fortran/ { state = 2; next }
  state == 1 && /^## / { state = 5; next }
  state == 2 && /^```/ { state = 3; next }
  state == 2 { print > prog; next }
  state == 3 && /^```text/ { state = 4; next }
  state == 4 && /^```/ { state = 5; next }
  state == 4 { print > expected; next }
  END {
    if (state != 5) { print "ERROR: README Example section needs one fortran block and one text block" > "/dev/stderr"; exit 2 }
  }
' "$readme"

gfortran -std=f2018 -fcheck=all -I"$tmp" -J"$tmp" "$src" "$tmp/roots_demo.f90" -o "$tmp/roots_demo" \
  -L"$lib" -Wl,-rpath,"$lib" -lricemath_roots_capi -lpthread -ldl -lm
LD_LIBRARY_PATH="$lib" "$tmp/roots_demo" > "$tmp/actual.txt"

if ! diff -u "$tmp/expected.txt" "$tmp/actual.txt"; then
  echo "FAIL: the README Example output differs from the program output" >&2
  exit 1
fi
echo "readme_example: the README program compiles, runs and prints the shown output"
