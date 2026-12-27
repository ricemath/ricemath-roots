#!/usr/bin/env bash
# Copyright (c) 2026 Kevin J. Rice
# Copy LICENSE-MIT, LICENSE-APACHE and NOTICE from the repository root into python/ before maturin
# builds a wheel. maturin gives no error for a missing licence file, so this script stops instead.
# Run it from anywhere; it works from the repository root. Usage: stage_licences.sh
set -euo pipefail

ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
cd "$ROOT"
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do
  [ -f "$f" ] || { echo "stage_licences.sh: $f is missing in the repository root" >&2; exit 1; }
done
cp LICENSE-MIT LICENSE-APACHE NOTICE python/
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do
  [ -f "python/$f" ] || { echo "stage_licences.sh: python/$f was not copied" >&2; exit 1; }
done
