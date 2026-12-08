#!/usr/bin/env bash
# Build the WebAssembly module and stage it with the licence files in wasm/js/ for npm pack or publish.
# The copied files are git-ignored; never commit a built .wasm.
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd "$here/.." && pwd)"
# CARGO_FLAGS: extra flags, for example "--offline --locked -j 2" in the gate.
# shellcheck disable=SC2086 # word splitting of CARGO_FLAGS is intended
cargo build --release --target wasm32-unknown-unknown --manifest-path "$here/Cargo.toml" ${CARGO_FLAGS:-}
target_dir="${CARGO_TARGET_DIR:-$root/target}"
cp "$target_dir/wasm32-unknown-unknown/release/ricemath_roots_wasm.wasm" "$here/js/roots.wasm"
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do
  cp "$root/$f" "$here/js/$f"
done
echo "staged in $here/js: roots.wasm LICENSE-MIT LICENSE-APACHE NOTICE"
