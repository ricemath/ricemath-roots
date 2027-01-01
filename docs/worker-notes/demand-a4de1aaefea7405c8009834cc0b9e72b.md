Resolve the retained merge conflicts while preserving both sides' rules and checks.
Inspect the existing parts implementation and reproduce the gate self-test failure.
Repair only the task's affected tooling and run focused checks; the factory runs the whole gate.
Reproduced the missing-Python assertion in the isolated prerequisite regression test; resolved conflict markers and moved generation after prerequisite validation.
Prerequisite regression now passes. Found and repaired an additional packet requirement: bibliography --check must rewrite release-only files; enhanced its Rust regression test.
