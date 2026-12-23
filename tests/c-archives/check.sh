#!/usr/bin/env bash
# Given supported fixed CPU levels, replay their C archives against baseline bits.
set -euo pipefail
cd "$(dirname "$0")/../.."
rustc tests/c-archives/cpu.rs -o target/archive-cpu-check
cargo build --offline --locked -j 2 --release -p ricemath-roots-capi --features catalog --target-dir target/archive-catalog
cargo run --offline --locked -j 2 --quiet -p ricemath-roots-wasm --features catalog --example catalog_results > target/archive-baseline.tsv
for level in baseline x86-64-v3 x86-64-v4; do
  flags='-C target-feature=-fma'
  if [[ "$level" != baseline ]]; then flags="-C target-cpu=$level $flags"; fi
  RUSTFLAGS="$flags" cargo build --offline --locked -j 2 --release -p ricemath-roots-capi --target-dir "target/archive-$level"
  if ! target/archive-cpu-check "$level"; then
    printf '%s\n' "C archive replay: $level built and not run (processor level unavailable)"
    continue
  fi
  for kind in static shared; do
    if [[ "$kind" == static ]]; then
      library=("target/archive-$level/release/libricemath_roots_capi.a")
    else
      library=(-L "target/archive-$level/release" -lricemath_roots_capi)
    fi
    cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include tests/c-archives/replay.c "${library[@]}" -ldl -lpthread -lm -o "target/archive-$level/replay-$kind"
    LD_LIBRARY_PATH="$PWD/target/archive-$level/release" "target/archive-$level/replay-$kind" "$PWD/target/archive-catalog/release/libricemath_roots_capi.so" < target/archive-baseline.tsv > "target/archive-$level/replay-$kind.txt"
    cmp target/archive-baseline/replay-static.txt "target/archive-$level/replay-$kind.txt"
  done
  cat "target/archive-$level/replay-static.txt"
  LD_LIBRARY_PATH="$PWD/target/archive-$level/release" node tests/c-archives/replay.mjs "target/archive-$level/replay-shared" "$PWD/target/archive-catalog/release/libricemath_roots_capi.so" target/archive-baseline.tsv
done
