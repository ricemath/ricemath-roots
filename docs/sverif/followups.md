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
