Fix the reported typing and unused-attribute findings in the Python catalog replay.
Preserve callback behavior and exact-bit coverage; edit only authorized task files.
Run focused Python checks and replay tests, then the configured project gate.
Reproduced 17 pyright findings; added structural ctypes protocols, result casts and explicit replay narrowing; validating Ruff and Pyright together.
Focused package tests pass: 86 tests in 0.35 s; replay matched 3484 native and 418 Python catalog lines. Catalog-feature clippy also passed.
Pyright is clean; Ruff check/format and replay-file Vulture pass. Full gate is running; workspace tests and validation report passed.
Full gate passed Rust/C/Wasm checks, then Go hit the read-only default build cache; rerunning with build and lint caches under target/.
Measured Python gate step: 0.90 s, 86 tests passed; replay totals remain 3484 native and 418 Python. Default library exports no catalog symbols.
Gate rerun again passed Rust, C and Wasm checks; Go is rebuilding its cache in the writable target directory. No source changes needed for the environment.
Go build passed with writable cache; staticcheck needs XDG_CACHE_HOME redirected too. Rerun gate with all caches under target/.
Go staticcheck and golangci-lint passed with 0 issues; gate has reached race-detector tests and benchmarks. All reported Python findings remain resolved.
Complete: full tools/gate.sh exited 0 and ended GATE GREEN, with GOCACHE, GOLANGCI_LINT_CACHE and XDG_CACHE_HOME directed under target/.
Final validation: Pyright 0 errors; Ruff check/format passed; replay-file Vulture clean; 86 Python tests passed; 3484 native and 418 Python replay lines matched; measured Python gate step 0.90 s. Cargo.lock and C header unchanged. Launcher handles commits.
