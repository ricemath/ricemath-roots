#!/bin/bash
# Builds the COBOL tests with GnuCOBOL (cobc 3 or later) and runs them against the C library in target/release.
# Build the C library first: cargo build --release -p ricemath-roots-capi
# Usage: bash cobol/run_tests.sh [test-name ...]   (default: every file in cobol/test/*.cob)
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$here/.."
lib="$root/target/release"
[ -f "$lib/libricemath_roots_capi.a" ] || { echo "ERROR: build the C library first" >&2; exit 1; }
command -v cobc >/dev/null || { echo "ERROR: cobc (GnuCOBOL 3 or later) is not installed" >&2; exit 1; }
major=$(cobc --version | head -n 1 | grep -Eo '[0-9]+\.[0-9]+' | head -n 1 | cut -d. -f1)
[ "${major:-0}" -ge 3 ] || { echo "ERROR: GnuCOBOL 3 or later is needed" >&2; exit 1; }
out="$root/target/cobol"
mkdir -p "$out"
names=("$@")
if [ ${#names[@]} -eq 0 ]; then
  for f in "$here"/test/*.cob; do names+=("$(basename "$f" .cob)"); done
fi
for n in "${names[@]}"; do
  cobc -x -free -Wall -I "$here/copybooks" -o "$out/$n" "$here/test/$n.cob" "$here/src/trampoline.c" \
    -L "$lib" -lricemath_roots_capi -lm -ldl -lpthread
  (cd "$root" && "$out/$n")
done
echo "COBOL TESTS PASSED"
