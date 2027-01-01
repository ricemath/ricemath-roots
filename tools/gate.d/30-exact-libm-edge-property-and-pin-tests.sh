# Replay the public numerical calls on the host and the existing ARM64 test platform.
step "Plain API: pinned libm, edge inputs and complete public-name coverage"
cargo test --offline --locked $J -p ricemath-roots --test plain_api --test edge_inputs --test api_names
step "Plain API: ARM64 pin replay under qemu-user"
PINS_QEMU=$(command -v qemu-aarch64-static || command -v qemu-aarch64 || true)
if ! require_target aarch64-unknown-linux-gnu; then
  fail "rust target aarch64-unknown-linux-gnu is not installed; ARM64 pin replay"
elif [ -z "$PINS_QEMU" ]; then
  fail "qemu-aarch64 is not installed; ARM64 pin replay"
elif ! have aarch64-linux-gnu-gcc >/dev/null; then
  fail "aarch64-linux-gnu-gcc is not installed; ARM64 pin replay"
elif [ ! -d /usr/aarch64-linux-gnu ]; then
  fail "sysroot /usr/aarch64-linux-gnu is missing; ARM64 pin replay"
else
  CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
  CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="$PINS_QEMU -L /usr/aarch64-linux-gnu" \
    cargo test --offline --locked $J -p ricemath-roots --features simd \
      --target aarch64-unknown-linux-gnu --test plain_api
fi
