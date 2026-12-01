Review the existing ctypes package and reported post-check findings.
Fix AST type narrowing and exercise required public/native fields without lint suppressions.
Keep changes within the six Python files and gate; run focused checks and the full gate.
The existing package is complete; post-check failures concern AST narrowing, stub exports, and dynamically accessed ABI fields.
Pyright, refurb and vulture pass after explicit type narrowing and public/native field checks. Focused tests exposed a dataclass AST pattern mismatch; simplifying it and reducing the line count next.
Focused Python tests pass (3 tests, 0.20 seconds). All reported analyzer findings are addressed; reducing duplicated export formatting before the full gate.
The three focused tests pass, including the corrected dataclass stub check and native ABI checks. Full project gate is running; dependencies and fixtures remain unchanged.
Full gate passed Rust, C and WebAssembly checks but Go could not write its default cache. Re-running with GOCACHE and GOLANGCI_LINT_CACHE under target/; all Python analyzers now pass.
Go checks now pass with all tool caches directed into target/. Moved ABI checks into the existing precision loop to reduce test scaffolding; waiting for cross builds and final Python gate steps.
Reduced duplicate export formatting and test scaffolding; direct solver/default references also satisfy vulture without suppressions. Final Python checks and full gate are next. The module split remains deferred because of the six-file budget.
Final changes use typed AST narrowing, declared stub exports, and direct checks of required public/error/native fields. Final ruff/type/dead-code checks and the gate are running with writable caches; no git writes are performed.
Ruff check/format, pyright, refurb and vulture all pass. The six Python files total 391 lines and the gate adds 9 lines, meeting the 400-line code budget. Module split is deferred to a later row because of the six-file budget.
Complete: the final full gate exits 0 and ends GATE GREEN; both Python tests pass in 0.14 seconds. Cargo.lock is unchanged, diff whitespace checks pass, and the launcher will save/commit the files.
