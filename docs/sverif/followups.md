KEY_TAIL: SVERIF-FIX-R4-1-HALLEY-SCIPY-STEP
TITLE: Roots SVERIF R4 fix 1: make the halley step follow the scipy rule (F13)
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F13 of docs/sverif/report.md (D2.9, grade C): `newton_and_halley_follow_the_scipy_iterates` in tests/sverif.rs is ignored because `next_point` of src/newton.rs always divides by 1 - adj, while scipy applies the Halley correction only when |adj| < 1 and otherwise takes the Newton step. Change the step, then remove the `#[ignore]`. Also explain the 4 rows aps.09.02 to aps.09.05.dense1 where the crate point is neither the scipy step nor the safeguard midpoint.
Turns on: `newton_and_halley_follow_the_scipy_iterates`.
Files it may change: src/newton.rs, tests/sverif.rs, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a halley start where |adj| >= 1, when halley takes step 1, then the step is the Newton step, as in scipy.
2. Given the fresh halley rows of tools/sverif/fresh_points.py, when `cargo test --offline --test sverif` runs, then `newton_and_halley_follow_the_scipy_iterates` is not ignored and passes.
3. Given the head, when `tools/gate.sh` runs, then its last line is `GATE GREEN`.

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
