# Notes
Plan: remove the #[expect(dead_code)] on `mod common;` in 5 test/example files by using or narrowing the shared common module, no arithmetic change; lower baseline.
- 2026-12-17T04:24:37Z launcher: no commit for 60 s; 162 s elapsed. Files changed so far: capi/tests/replay.rs, capi/tests/threads.rs, docs/worker-notes/demand-563a2e2b641a4feab8a6e9e9e01da1bf.md, tests/bracket.rs, tests/brent.rs, wasm/examples/catalog_results.rs.
- clippy -D warnings passes with const use blocks, baseline lowered by 5; next: check_lints and gate
- 2026-12-17T04:26:09Z launcher: no commit for 60 s; 255 s elapsed. Files changed so far: capi/tests/replay.rs, capi/tests/threads.rs, docs/worker-notes/demand-563a2e2b641a4feab8a6e9e9e01da1bf.md, tests/bracket.rs, tests/brent.rs, tools/lint/baseline.txt, wasm/examples/catalog_results.rs.
- 2026-12-17T04:27:15Z launcher: no commit for 61 s; 321 s elapsed. Files changed so far: capi/tests/replay.rs, capi/tests/threads.rs, docs/worker-notes/demand-563a2e2b641a4feab8a6e9e9e01da1bf.md, tests/bracket.rs, tests/brent.rs, tools/lint/baseline.txt, wasm/examples/catalog_results.rs.
