Fix attempt: the diff is 675 lines, budget 400. Compact src/batch.rs, kernel.rs, tests/batch.rs; same behaviour and cases.
Then cargo fmt, focused tests, tools/gate.sh. The check_lints.py reuse digest has nothing for Rust solver code.
- read the files; rewriting the three compactly now.
