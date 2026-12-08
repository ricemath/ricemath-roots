KEY_TAIL: SVERIF-FIX-R3-1-NEWTON-SCIPY-STEP
TITLE: Roots SVERIF R3 fix 1: explain and close the newton step of aps.12.11.dense1 (F11)
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F11 of docs/sverif/report.md (D2.9, grade C): `newton_and_halley_follow_the_scipy_iterates` in tests/sverif.rs is ignored because newton step 1 of the fresh row aps.12.11.dense1 is about 11 ulp from the scipy iterate (crate 4.533407304345186e0, scipy 4.533407304345191e0). Show the cause: compare the bits of f and f' of aps12 at x0 in the libm catalog function and in the numpy function of tools/sverif/fresh_points.py. If the function values differ, make the oracle log the scipy step from the values the crate sees (or the test compare the step from the same f and f'), regenerate tests/sverif/generated/fresh_points.tsv with the generator, and turn the test on. If the crate step is wrong, keep the test ignored and record a new finding; do not fix src/ in this row.
Turns on: `newton_and_halley_follow_the_scipy_iterates`.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tools/sverif/fresh_points.py and the catalog function of aps12, when f and f' at the start of aps.12.11.dense1 are compared, then docs/sverif/report.md records whether their bits are equal and the cause of the 11 ulp step.
2. Given the head, when `cargo test --offline --test sverif` runs, then `newton_and_halley_follow_the_scipy_iterates` is not ignored and passes, or it is ignored and names a finding of the report that states a wrong crate step.
3. Given the head, when `cargo test --offline --test sverif` runs, then every test that is not ignored passes and each new test ends in under 5 seconds.
4. Given the head, when `tools/gate.sh` runs, then its last line is `GATE GREEN`.

KEY_TAIL: SVERIF-FIX-R3-2-SOLVER-MODULE-DOCS
TITLE: Roots SVERIF R3 fix 2: citation and f32 rule in the solver module docs (F6, F7)
SIZE: m
DEPENDS_ON: none
TEXT:
Findings F6 (D6.2) and F7 (D6.4) of docs/sverif/report.md, grade B, doc only. F6: src/bisect.rs has no citation section; spec/bisect.yaml:11 holds a citation with `read: none`; state that citation and its read level in the module doc. F7: no solver doc states the D45 rule (the solver works in the caller's type `T`, no promotion to f64); add one doc sentence to each solver module. No ignored test; change doc comments only, no code line.
Files it may change: src/bisect.rs, src/brent.rs, src/toms748.rs, src/chandrupatla.rs, src/itp.rs, src/ridders.rs, src/newton.rs, src/bracket.rs, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given src/bisect.rs, when its module doc is read, then it gives the citation of spec/bisect.yaml with the read level `none`.
2. Given each of the 8 solver modules, when its doc is read, then it states that the solver computes in the caller's float type with no promotion to f64.
3. Given the head, when src/ is compared with the base, then only doc comment lines are changed.
4. Given the head, when `tools/gate.sh` runs, then its last line is `GATE GREEN`.

KEY_TAIL: SVERIF-FIX-R3-3-BATCH-AND-SIMD-SPECS
TITLE: Roots SVERIF R3 fix 3: spec or owner row for the batch, simd and VERSION items (F5)
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F5 (D1.16) of docs/sverif/report.md, grade B. The public items `batch::{bisect_batch, chandrupatla_batch, batch_kernel, BatchError, BATCH_CHUNK}`, `BatchFloat`, `Scalar`, `VERSION` and feature `simd` have no spec in spec/ and no owner row id on record in the repository. Write a spec file for each item group (status and citation as the other specs), or record the owner row id that added it (read the row by task id, never by a board read). docs/sverif/proposed/brent_batch.yaml is a proposal and may be the start. No ignored test.
Files it may change: spec/batch.yaml, spec/simd.yaml, spec/version.yaml, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each public item named in F5, when spec/ is read, then a spec file names it or the report gives the owner row id that added it.
2. Given the gate step that checks the specs, when it runs, then it reports every spec consistent.
3. Given the head, when `tools/gate.sh` runs, then its last line is `GATE GREEN`.

KEY_TAIL: SVERIF-FIX-R3-4-WASM-DOCS-AND-METHOD-TEST
TITLE: Roots SVERIF R3 fix 4: expand_bracket in the wasm doc and a bad method test (F8, F9)
SIZE: m
DEPENDS_ON: none
TEXT:
Findings F8 (D6.6) and F9 (D5.6) of docs/sverif/report.md, grade B. F8: docs/wasm.md names 8 functions but not `expand_bracket`, which wasm/src/lib.rs exports and wasm/js/roots.d.ts declares; add it to the function list. F9: no Node test calls a raw wasm export with a bad method index (wasm/src/lib.rs:71,165, wasm/js/roots.js:36); add a case to tools/wasm-replay/smoke.mjs that asserts the UNKNOWN_METHOD status. If the status is wrong, record a new finding and do not fix wasm/ in this row.
Files it may change: docs/wasm.md, tools/wasm-replay/smoke.mjs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given docs/wasm.md, when its function list is read, then it names `expand_bracket` with the other 8 solvers.
2. Given tools/wasm-replay/smoke.mjs, when the gate runs it, then a call of a raw export with a bad method index gets the UNKNOWN_METHOD status.
3. Given the head, when wasm/ is compared with the base, then no line is changed.
4. Given the head, when `tools/gate.sh` runs, then its last line is `GATE GREEN`.

KEY_TAIL: SVERIF-FIX-R3-5-README-COUNTS-AND-DOD-NAMES
TITLE: Roots SVERIF R3 fix 5: README evaluation counts and the Python package name (F12, F10)
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F12 (D6.7, grade B, doc only): README.md has no solver table with measured evaluation counts; add the counts from the `validation_report` run (the gate compares it with docs/validation), or link that table, and record the comparison. Finding F10 (D5.12, D5.14, grade A, doc only): docs/sverif/dod.md names `python/ricemath_roots/__init__.pyi` and `import ricemath_roots`; the package is `python/pyrmathroots`; correct the names in dod.md. No ignored test.
Files it may change: README.md, docs/sverif/dod.md, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given README.md, when its solver table is read, then each solver has evaluation counts equal to the counts of a fresh `validation_report` run.
2. Given docs/sverif/dod.md, when D5.12 and D5.14 are read, then they name the package `pyrmathroots` and its stub files.
3. Given the head, when `tools/gate.sh` runs, then its last line is `GATE GREEN`.

KEY_TAIL: SVERIF-FIX-R3-6-MISSING-DOCS-AND-MUTANTS
TITLE: Roots SVERIF R3 fix 6: run the missing_docs and mutation checks (F4)
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F4 of docs/sverif/report.md (grade B): D6.1 and D7.9 are still SKIPPED. D6.1: run `RUSTDOCFLAGS='-D missing_docs' cargo doc --offline --no-deps` and record the result. D7.9: run `cargo mutants --offline` on src/ (by module if the full run is too long for the row budget), read the bar of the done record by task id, and record caught, missed and each survivor with a reason. A missing doc or a missed mutant becomes a new finding, not a fix. This row needs permission to call `cargo doc` and `cargo mutants`.
Files it may change: docs/sverif/report.md, docs/mutants/*.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given docs/sverif/report.md, when D6.1 is read, then it has the result yes or no with the `cargo doc` command and its output.
2. Given docs/sverif/report.md, when D7.9 is read, then it has the result yes or no with the mutants counts, the bar and each survivor with a reason.
3. Given a result no, when the report is read, then it names a finding with a grade.
4. Given the head, when `tools/gate.sh` runs, then its last line is `GATE GREEN`.
