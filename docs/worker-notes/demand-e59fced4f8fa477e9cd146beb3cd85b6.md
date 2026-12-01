Implement the requested seeded property tests in tests/properties.rs only.
Read the shared API and solver contracts before choosing numerical assertions.
Run focused tests, a mutation check on a temporary copy, and the project gate.
The required worker notes are the sole additional task artifact.
The index is empty, so I read the API directly; the suite will test both precisions with explicit replay context and specialized bisection/expansion checks.
Wrote all eight properties for both precisions with 2000 cases per solver, endpoint edge cases, counted calls, and reproducible diagnostics; the first focused run is in progress.
Focused tests passed: 16 tests in 0.83 seconds. In a temporary build copy, changing bisection ExactZero to return lo caused both bracket and value properties to fail for both precisions, with solver, seed, and case diagnostics. The full gate is running.
Completed: all 16 focused tests pass, the deliberate lo-return mutation is detected in both precisions, and tools/gate.sh exits 0 with GATE GREEN. The only implementation addition is tests/properties.rs (253 lines); this required worker note is the additional artifact.
