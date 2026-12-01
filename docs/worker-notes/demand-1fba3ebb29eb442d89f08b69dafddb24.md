Task ROOTS-BATCH-LANE-EQUALITY-TESTS: add lane-equality tests to tests/batch.rs (scalar vs batch, bit for bit).
Plan: read tests/common, src/batch.rs, scalar solver signatures; add mod common expect and baseline line; write helpers and 5 tests.
Then run cargo test --test batch (default and --no-default-features), then tools/gate.sh.
