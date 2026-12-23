I will inspect the WASM build and loader, then add a SIMD128 pilot with bit comparisons.
I will measure both builds at the requested batch sizes and use the measured threshold for packaging.
I will document the decision and validate with focused Node tests and the repository gate.
Added fallback/override tests first; building the normal module to confirm they fail before the loader change. Candidate builds use separate target directories and explicit target features.
The two new selection tests failed on the original loader and pass after adding auto/off/on with a supplied SIMD candidate. Added independent catalog replays of both builds to the gate and a forced-build result/error comparison.
Both candidate catalog replays passed: 3484 catalog calls and 378 JavaScript calls each match native result bits. Loader checks and forced normal/SIMD result checks pass; benchmark sampling is in progress.
Benchmark completed: best speed-up 1.122x, below 1.2x, so retain the single-build npm package and do not expand the pilot to other libraries. All 397 fixture rows passed 2998 forced-build solver comparisons; documented measurements and loader use.
The first gate failed because the existing Rust benchmark-document test counted the new WASM rows as native batch rows. Marked WASM solver names as inline code to distinguish the tables; added a report check without weakening the existing test. npm size measurement needed a writable temporary cache and succeeded.
The benchmark report regression and all five SIMD Node tests pass (combined Node run under one second). Updated user pages and verified their example matches the README example; full gate is running again, with installed-package coverage added separately.
Installed-package tests passed offline: package metadata, tarball contents, load() and load(bytes), including fixture accuracy. The full gate has passed Rust tests, documentation and the native no_std checks and is continuing through platform checks.
Full gate continues through platform and binding checks; no further code or scope changes are needed. Installed npm package tests and all targeted SIMD checks remain green.
Awaiting the remaining full-gate binding checks; no new test failure reported. Candidate builds, generated-fixture equality, loader fallback, package installation and documentation checks have already passed focused validation.
The full gate passed all WASM stages, including both native-bit replays and all 397 fixture rows, then stopped in Go lint. Reproducing the unchanged Go lint commands to identify the cause before the final gate run.
Go lint failure was a read-only home cache, not a source finding. Restarted the unchanged full gate with XDG_CACHE_HOME, GOLANGCI_LINT_CACHE and npm_config_cache pointing to writable temporary directories; repository checks remain unchanged.
Final gate with writable temporary caches is in progress; all task-specific checks have passed. Monitoring remaining platform checks without changing source or test requirements.
Final gate with writable temporary caches is in progress; all task-specific checks have passed. Monitoring remaining platform checks without changing source or test requirements.
