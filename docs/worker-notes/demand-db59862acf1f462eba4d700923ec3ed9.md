# Worker notes: ROOTS-CAPI-MUTANTS-6-CAPI-MOD-CATALOG (round 2)
Prior round killed 4 mod.rs mutants, listed 1 equivalent, left the 4 catalog.rs mutants unreached (feature `catalog` off).
Plan: in capi/tests/mutants_6_capi_mod.rs, include capi/src/catalog.rs with `#[path]` when the feature is off,
so the default-feature mutants run compiles the mutated file; test rm_roots_catalog_len against common::catalog().len().
Then rerun cargo mutants, update the doc counts, run tools/gate.sh.
- added #[path] include of capi/src/catalog.rs + len test; passes, clippy checked; next: cargo mutants run
- clippy duplicate_mod blocked loading common twice; moved tests into #[cfg(test)] of catalog.rs, test file includes catalog.rs when feature off; tests+clippy green; next: cargo mutants
- hand-checked catalog.rs mutants Vec::new and return 1: killed (return 0 same assert); cargo mutants needs approval here; doc rewritten; next: gate
- 2026-12-08T11:01:32Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: capi/src/catalog.rs, capi/tests/mutants_6_capi_mod.rs, docs/mutants/capi-6-capi-mod.md, docs/worker-notes/demand-db59862acf1f462eba4d700923ec3ed9.md.
- 2026-12-08T11:02:32Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: capi/src/catalog.rs, capi/tests/mutants_6_capi_mod.rs, docs/mutants/capi-6-capi-mod.md, docs/worker-notes/demand-db59862acf1f462eba4d700923ec3ed9.md.
- 2026-12-08T11:03:33Z launcher: no commit for 60 s; 331 s elapsed. Files changed so far: capi/src/catalog.rs, capi/tests/mutants_6_capi_mod.rs, docs/mutants/capi-6-capi-mod.md, docs/worker-notes/demand-db59862acf1f462eba4d700923ec3ed9.md.
- 2026-12-08T11:04:33Z launcher: no commit for 60 s; 392 s elapsed. Files changed so far: capi/src/catalog.rs, capi/tests/mutants_6_capi_mod.rs, docs/mutants/capi-6-capi-mod.md, docs/worker-notes/demand-db59862acf1f462eba4d700923ec3ed9.md.
- 2026-12-08T11:05:33Z launcher: no commit for 60 s; 452 s elapsed. Files changed so far: capi/src/catalog.rs, capi/tests/mutants_6_capi_mod.rs, docs/mutants/capi-6-capi-mod.md, docs/worker-notes/demand-db59862acf1f462eba4d700923ec3ed9.md.
- 2026-12-08T11:06:34Z launcher: no commit for 60 s; 512 s elapsed. Files changed so far: capi/src/catalog.rs, capi/tests/mutants_6_capi_mod.rs, docs/mutants/capi-6-capi-mod.md, docs/worker-notes/demand-db59862acf1f462eba4d700923ec3ed9.md.
- 2026-12-08T11:07:34Z launcher: no commit for 60 s; 573 s elapsed. Files changed so far: capi/src/catalog.rs, capi/tests/mutants_6_capi_mod.rs, docs/mutants/capi-6-capi-mod.md, docs/worker-notes/demand-db59862acf1f462eba4d700923ec3ed9.md.
- 2026-12-08T11:08:34Z launcher: no commit for 60 s; 633 s elapsed. Files changed so far: capi/src/catalog.rs, capi/tests/mutants_6_capi_mod.rs, docs/mutants/capi-6-capi-mod.md, docs/worker-notes/demand-db59862acf1f462eba4d700923ec3ed9.md.
- tools/gate.sh: GATE GREEN. Done; cargo mutants rerun not run here (command needs approval in this session).
