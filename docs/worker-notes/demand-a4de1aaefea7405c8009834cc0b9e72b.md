Resolve the retained merge conflicts while preserving both sides' rules and checks.
Inspect the existing parts implementation and reproduce the gate self-test failure.
Repair only the task's affected tooling and run focused checks; the factory runs the whole gate.
Reproduced the missing-Python assertion in the isolated prerequisite regression test; resolved conflict markers and moved generation after prerequisite validation.
Prerequisite regression now passes. Found and repaired an additional packet requirement: bibliography --check must rewrite release-only files; enhanced its Rust regression test.
All six joined files preserve base entries. Page and exact-number checks pass. mw-test misread the nested bibliography path as a filter; rerunning with explicit Cargo test targets. Added a focused prerequisite regression test.
Focused mw-test run passed: parts (3), package versions (3), gate scope (1), prerequisite regression (1). Bibliography tests (12), Ruff, lint standard, shell syntax, user pages/text and exact numbers passed; full gate remains for factory.
Finished: all conflicts resolved, incoming exact-number rules/checks and release notes retained in AGENTS.md, tools/gate.sh and CHANGELOG.d/_frame.md. Final comparison preserved all entries in six joined lists; no ignored tracked files or conflict markers. 20 focused Rust tests and affected lint/check steps pass; whole gate deferred to factory as required.
