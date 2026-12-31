Inspect named test and base diff; correct unpacked-package skip behavior without weakening repository checks.
Then run focused bibliography integration tests and inspect resulting diff.
Avoid full gate per session limit; report focused evidence and remaining whole-gate status.
Focused `cargo test --offline --test bibliography` passed all 11 tests in 0.78s.
Diff check clean; only `tests/bibliography/main.rs` changed. Full gate intentionally not run per session rule.
Final: explicit missing-script assertion now distinguishes broken repository from unpacked package; focused tests pass.
