Inspect the merged pyo3 package and repository rules before editing.
Fix the reported static typing and unused stub findings while preserving the public API.
Reduce the implementation file count within the authorized package paths.
Run focused package checks and tools/gate.sh, and record outcomes here.

Inspection recorded: reproduced both Pyright errors; existing three package cases pass in 0.05 s. Consolidate errors and solver modules into lib.rs, then verify explicit public API use.

Typed AST and import fixes now pass Pyright; added direct record and typed error tests so Vulture can see the API uses. Checking package rebuild and the complete gate next.

Rebuilt package checks in progress; all static checks pass, and the wrapper module is excluded from the public signature scan because it is packaging metadata. No lint suppression or settings file was added.

Offline package rebuild succeeded through clippy and release build; wheel build is finishing. Root lockfile matches the base and all registry dependencies are authorized.
