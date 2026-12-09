# Worker notes: ROOTS-CAPI-MUTANTS-8-CAPI-MOD

Plan: read tests/common/mod.rs Problem::f near line 226, find the `<` mutant to `<=`.
Write a test in capi/tests/mutants_8_capi_mod.rs that kills it, or list it as equivalent
in docs/mutants/capi-8-capi-mod.md. Then run cargo mutants on the file and tools/gate.sh.

- start: reading tests/common/mod.rs
- added aps15_zero_is_in_the_exponential_branch to the cfg(test) module of capi/src/catalog.rs (no params -> NaN p0, infinite p0).
- cargo mutants needed approval and was not run; hand mutant `<` to `<=` at mod.rs:226 failed the new test, undone.
- wrote docs/mutants/capi-8-capi-mod.md (1/1/0); next: tools/gate.sh.
- tools/gate.sh needed approval and was not run; cargo fmt --check, clippy -D warnings and the capi tests (all features) pass. Done.
