Implement Python catalog replay with native test callbacks and arithmetic Python callbacks.
Keep the public C API, fixtures, dependencies, and default library unchanged.
Start with replay tests, then add callback support and the gate integration.
Run focused lint/replay checks and the full project gate; record counts and timings here for the launcher commit.
CodeGraph status matches this checkout but its index contains no code; read the named sources directly. Confirmed TSV format and the ten arithmetic families; reuse shared status/detail handling.
Added replay tests first; initial collection failed because the package/library were not built. Implemented feature-gated C callbacks and shared Python native path; catalog Clippy passes. Adjusting tests to the repository's strict Ruff conventions before the focused build/replay.
First focused replay matched all 3484 native records. Python replay exposed division-by-zero semantics at the fun2 pole; added signed IEEE infinity handling to the arithmetic division helper. Added null and out-of-range callback coverage in both precisions.
Focused checks now pass: 86 tests in 0.54s, 3484 native and 418 Python equal-bit replay records. Verified default-library nm exports no catalog symbols, header and Cargo.lock unchanged, and both replay tests fail naming RICEMATH_ROOTS_CATALOG when unset. Full gate running.
Full gate passed workspace Clippy, lint baselines, C/JavaScript/Python/shell lint, standard Rust tests and doctests; now running no_std validation. Changes remain within the authorized implementation paths plus required worker notes.
Full gate exit 1, elapsed 70.39s; Python package gate step Nones; replay counts 3484 native and 418 Python.
Full gate stopped at Go after 70.39s because the default Go build cache is read-only in this sandbox; all earlier steps passed, including WASM replay. Rerun with GOCACHE in a writable temporary directory, without repository configuration changes.
The gate rerun has again passed Rust/no_std, C, and WASM checks and reached Go with a writable cache. No further implementation changes needed; waiting for the remaining gate steps and Python step timing.
Full gate exit 1, elapsed 51.64s; Python package gate step Nones; replay counts 3484 native and 418 Python.
Go build succeeded with GOCACHE override, then staticcheck hit the same sandbox restriction in its own default cache. Rerun with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE also directed to temporary writable caches; no source changes.
All cache overrides worked: Go staticcheck and golangci-lint passed; full gate reached Go race tests and benchmarks. Waiting for final Python catalog step and final GATE GREEN.
