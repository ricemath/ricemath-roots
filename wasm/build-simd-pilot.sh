#!/usr/bin/env bash
# Build candidates in separate target trees; never stage the pilot in the npm package.
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p target/wasm
for feature in normal simd128; do
  flags="${RUSTFLAGS:-} -C target-feature=-simd128"
  if [ "$feature" = simd128 ]; then flags="${RUSTFLAGS:-} -C target-feature=+simd128"; fi
  for catalog in default catalog; do
    extra=()
    if [ "$catalog" = catalog ]; then extra=(--features catalog); fi
    RUSTFLAGS="$flags" nice -n 10 cargo build --offline --locked -j 2 --release \
      --target wasm32-unknown-unknown --target-dir "target/wasm-pilot-$feature" \
      -p ricemath-roots-wasm "${extra[@]}"
    cp "target/wasm-pilot-$feature/wasm32-unknown-unknown/release/ricemath_roots_wasm.wasm" \
      "target/wasm/pilot-$feature-$catalog.wasm"
  done
done
