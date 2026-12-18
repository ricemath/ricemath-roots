# Worker notes: ROOTS-WHEELS-AARCH64-RUSTUP-NO-COMPONENT-CONFLICT

- Plan: export RUSTUP_TOOLCHAIN=stable in wheel-in-image.sh after the rustup install, and in the macOS/Windows build and test steps' env, so rust-toolchain.toml components (clippy, rustfmt) are ignored.
- rust-toolchain.toml, the matrix and the publish job stay unchanged.
- Add a gate check in tools/gate.sh that the in-image script exports RUSTUP_TOOLCHAIN=stable before maturin build.
- Then run tools/gate.sh and confirm GATE GREEN.
