Resolve the three launcher merge conflicts while preserving both sides' behavior and documentation.
Fix the reported C lint failures without suppressing checks or changing fixture data.
Run focused checks, then the declared tools/gate.sh command and record its result.
Keep the authorized checkout and leave git metadata to the launcher.
Resolved all three conflict blocks: retained base smoke-test helpers, branch boolean checks and braces, and updated batch kernel docs for runtime SIMD selection. Focused C lint is running.
Focused clang-tidy passed; full gate passed fixture/spec checks, formatting, clippy, C lint, JavaScript/Python/shell lint and is compiling workspace tests. An extra focused cargo command rejected mixed --doc/--test flags; the gate runs both correctly.
Gate passed Rust workspace/no_std tests and doctests, C smoke (202 checks), C examples, and WebAssembly replay; Go failed only because its default cache is read-only. Rerunning with GOCACHE in target/.
Second gate reached Go lint after Go build/vet passed; staticcheck also needs a writable cache. Set XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under target/ for the complete gate rerun.
Writable cache rerun passed Go staticcheck/golangci-lint with zero issues and race tests; gate is completing Go cross builds. No further source changes were needed.
Complete: tools/gate.sh exited 0 with GATE GREEN using writable GOCACHE, XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under target/. All conflicts resolved, C lint passes, and both kernel names are covered by the batch doctest.
