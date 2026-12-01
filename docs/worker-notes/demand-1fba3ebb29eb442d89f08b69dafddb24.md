Task ROOTS-BATCH-LANE-EQUALITY-TESTS: add lane-equality tests to tests/batch.rs (scalar vs batch, bit for bit).
Plan: read tests/common, src/batch.rs, scalar solver signatures; add mod common expect and baseline line; write helpers and 5 tests.
Then run cargo test --test batch (default and --no-default-features), then tools/gate.sh.
Done: tests/batch.rs (expect mod common, same/check/catalog_lanes, 5 tests) and baseline line tests/batch.rs 1.
cargo test --test batch passes (default and no-default-features, 7 tests); clippy -D warnings and fmt --check clean for tests/batch.rs.
tools/gate.sh could not run: the permission layer refused it (needs approval). Not retried. Left for the owner/launcher.
