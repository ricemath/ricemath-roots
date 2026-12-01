# Platforms

## Release CI: how to run

The `release-ci` workflow runs only on a pushed version tag matching `v*` or
when started by hand. To start it by hand, use the repository's Actions page or
run `gh workflow run release-ci.yml --ref <branch>` with the desired branch.

The jobs are:

- `gate`: `ubuntu-latest`, running `tools/gate.sh` and checking that its last
  line is `GATE GREEN`. It installs Rust with clippy, rustfmt, the
  `thumbv7em-none-eabihf` and `wasm32-unknown-unknown` targets, and Node 22.
  Optional tools that are absent keep the gate's own `SKIPPED` path.
- `native`: `macos-latest` (Apple arm64), `windows-latest` (x86_64 MSVC), and
  `ubuntu-24.04-arm` (Linux aarch64). Each runs the release workspace tests
  and builds the C library and its C smoke test when `capi/tests/smoke.c` exists.
  Linux and macOS use `cc`; Windows uses MSVC and Rust's reported system libraries.
- `emulated`: `ubuntu-latest`, using cross-rs with QEMU user emulation inside
  its Docker images for `s390x-unknown-linux-gnu` (big-endian) and
  `riscv64gc-unknown-linux-gnu`. Each runs the root crate's release tests,
  including the full fixture replay with the spec tolerances.

Runner minutes for macOS, Windows, and arm runners count against the account
in a private repository. This workflow performs no publishing.

The result table of each run is added to this page by hand after the run.
