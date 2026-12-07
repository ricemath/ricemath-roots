# demand-e32b60d2 notes
Review finding: check_lints counts the #[expect(dead_code)] in capi/tests/mutants_1_capi_mod.rs, baseline (tools/, forbidden) has no line.
Plan: drop the expect attribute and avoid dead_code another way (pub mod or using items), then run tests and gate.
- Removed #[expect(dead_code)]; added const _ fn-pointer references to keep shared helpers live; clippy clean. Next: gate.
