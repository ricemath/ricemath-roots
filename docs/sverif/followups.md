KEY_TAIL: SVERIF-FIX-R5-1-CUBIC-ROOTS-SPREAD
TITLE: Roots SVERIF R5 fix 1: cubic_roots keeps the small roots when one root is large (F15, F16)
SIZE: m
DEPENDS_ON: none
TEXT:
Findings F15 and F16 of docs/sverif/report.md (D2.14, grade C). F15: `cubic_roots` in src/polynomial.rs loses 2 to 3 digits of the small roots when one root is large (fresh rows cubic.f64.rand5, cubic.f64.big1, cubic.f32.big1 of tests/sverif/generated/fresh_points.tsv; for rand5 the error is 8.3e-12 against a condition bound of 1.9e-14). F16: for the f32 row cubic.f32.big2 (x^3 + 1e4 x^2 + c1 x + c0) the pair of small roots comes back with the imaginary part 0.19 where the oracle has 0.012. Make both results meet the condition bound of the spec (for example polish the roots against the original coefficients, or deflate by the largest root first) and turn on the two ignored tests.
Turns on: `cubic_roots_keep_the_small_roots_when_one_root_is_large`, `cubic_roots_f32_keep_the_complex_pair_when_b_is_large`.
Files it may change: src/polynomial.rs, spec/polynomial/polynomial.yaml, tests/polynomial.rs, tests/sverif.rs, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the rows cubic.f64.rand5, cubic.f64.big1 and cubic.f32.big1, when `cubic_roots` runs, then each root is within the condition bound of the row.
2. Given the row cubic.f32.big2, when `cubic_roots` runs, then the imaginary parts equal the oracle within the condition bound of the row.
3. Given the head, when `cargo test --offline --test sverif` runs, then the two ignored tests of F15 and F16 are not ignored and pass.
4. Given the head, when `tools/gate.sh` runs, then its last line is `GATE GREEN`.

KEY_TAIL: SVERIF-FIX-R4-2-MUTATION-RUNS
TITLE: Roots SVERIF R4 fix 2: mutation run over the solver modules (F14)
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F14 of docs/sverif/report.md (D7.9, grade B): no fresh mutation result covers batch, batch/kernel, bracket, brent, chandrupatla, itp, newton, ridders, simd and toms748 (848 mutants). Run cargo-mutants per module group with a longer budget and record each result with its survivors and reasons. No ignored test.
Files it may change: docs/sverif/report.md, docs/mutants/.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each module group, when cargo-mutants has run, then the report gives mutants, caught, unviable and missed counts.
2. Given a missed mutant, when the report is read, then it has a test that kills it or a reason.
3. Given the head, when `tools/gate.sh` runs, then its last line is `GATE GREEN`.

STATUS OF THE FINDINGS (SVERIF-FIX-OPEN-FINDINGS)
- F15: repaired. `cargo test --offline --test sverif cubic_roots_keep_the_small_roots_when_one_root_is_large` passes; it failed before the change (the small roots lost 2 to 3 digits). The real pair is polished against the original cubic and the sum of the pair is taken from the product form when `b + r` cancels.
- F16: repaired. `cargo test --offline --test sverif cubic_roots_f32_keep_the_complex_pair_when_b_is_large` passes; the imaginary part was 0.19 and is now within the bound of the row.
- F14: open. It needs a cargo-mutants run per module group (batch, bracket, brent, chandrupatla, itp, newton, ridders, simd, toms748). This task runs no mutation test. Needed: the run with a longer budget and the counts (mutants, caught, unviable, missed) in docs/sverif/report.md.
