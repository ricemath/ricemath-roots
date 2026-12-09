# Worker notes: ROOTS-CAPI-MUTANTS-8-CAPI-MOD

Plan: read tests/common/mod.rs Problem::f near line 226, find the `<` mutant to `<=`.
Write a test in capi/tests/mutants_8_capi_mod.rs that kills it, or list it as equivalent
in docs/mutants/capi-8-capi-mod.md. Then run cargo mutants on the file and tools/gate.sh.

- start: reading tests/common/mod.rs
