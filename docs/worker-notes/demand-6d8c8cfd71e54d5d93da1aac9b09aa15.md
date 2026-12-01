Implement Python catalog replay with native test callbacks and arithmetic Python callbacks.
Keep the public C API, fixtures, dependencies, and default library unchanged.
Start with replay tests, then add callback support and the gate integration.
Run focused lint/replay checks and the full project gate; record counts and timings here for the launcher commit.
CodeGraph status matches this checkout but its index contains no code; read the named sources directly. Confirmed TSV format and the ten arithmetic families; reuse shared status/detail handling.
Added replay tests first; initial collection failed because the package/library were not built. Implemented feature-gated C callbacks and shared Python native path; catalog Clippy passes. Adjusting tests to the repository's strict Ruff conventions before the focused build/replay.
First focused replay matched all 3484 native records. Python replay exposed division-by-zero semantics at the fun2 pole; added signed IEEE infinity handling to the arithmetic division helper. Added null and out-of-range callback coverage in both precisions.
