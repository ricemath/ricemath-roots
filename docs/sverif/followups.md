KEY_TAIL: SVERIF-FIX-R2-1-CORE-PROPERTY-TESTS
TITLE: Roots SVERIF R2 fix 1: test the last SKIPPED crate properties (F4)
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F4 of docs/sverif/report.md, crate part: D2.9 (newton and halley steps against the scipy `newton` iterates, from oracle output of tools/sverif/fresh_points.py), D2.10 (ITP at most B + 1 evaluations on every fresh row), D2.12 (`attach_derivative` against the closed forms 1/(2x), 1/p, 1/(3x^2) within 2 ulp), D2.13 (no std float call outside the `Float` impl), D3.15 (f32 pole and overflow kinds give `NonFiniteValue` or `NoSignChange`, never a wrong `Ok`), D3.16 (table of 4 error variants x 9 solvers), D4.11 (f32 run of an f64 function within the f32 route O bound). No ignored test today; a failing statement becomes an ignored test that names a new finding, not a fix.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the head, when `cargo test --offline --test sverif` runs, then every test that is not ignored passes and each new test ends in under 5 seconds.
2. Given docs/sverif/report.md, when it is read, then D2.9, D2.10, D2.12, D2.13, D3.15, D3.16 and D4.11 each have the result yes or no with a test name or a command as evidence.
3. Given a statement with the result no, when tests/sverif.rs is read, then its test is ignored and names a new finding of the report.
4. Given the head, when `tools/gate.sh` runs, then its last line is `GATE GREEN`.

KEY_TAIL: SVERIF-FIX-R2-2-BINDING-LISTS
TITLE: Roots SVERIF R2 fix 2: check the D5 function lists of each binding (F4)
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F4 of docs/sverif/report.md, binding part: D5.1 to D5.18 of docs/sverif/dod.md (the C, wasm, Python and Go function lists and their replay counts). The error paths of D5 are closed (F3). Check each list with a command or a test and record it in the report. No ignored test today; a missing function or a wrong count becomes a new finding, not a fix.
Files it may change: docs/sverif/report.md, tests/sverif.rs.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given docs/sverif/report.md, when it is read, then each of D5.1 to D5.18 has the result yes or no with a command and its output or a test name.
2. Given a binding, when its D5 list is compared with the exported names, then each missing name is a finding of the report.
3. Given the head, when `cargo test --offline --test sverif` runs, then every test that is not ignored passes.
4. Given the head, when `tools/gate.sh` runs, then its last line is `GATE GREEN`.

KEY_TAIL: SVERIF-FIX-R2-3-DOCS-AND-TOOL-CHECKS
TITLE: Roots SVERIF R2 fix 3: check the doc, lint and mutation statements (F4)
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F4 of docs/sverif/report.md, document and tool part: D1.13 (doc read), D1.16 (each public item beyond the PLAN.md scope has a spec or an owner row; the row ids are read by task id, not by a board read), D6.1 to D6.9 (documentation statements), D7.4 and D7.5 (route tolerances only in the fixture header and tests/common/replay.rs; each spec validation file replays routes O, X and P), D7.9 (`cargo mutants --offline` result against the bar of the done record). No ignored test today.
Files it may change: docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given docs/sverif/report.md, when it is read, then D1.13, D1.16, D6.1 to D6.9, D7.4, D7.5 and D7.9 each have the result yes, no or SKIPPED with a named missing tool or source, and the evidence.
2. Given a statement with the result no, when the report is read, then it names a finding with a grade.
3. Given the head, when `tools/gate.sh` runs, then its last line is `GATE GREEN`.
