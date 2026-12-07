KEY_TAIL: SVERIF-FIX-1-ORACLE-REGEN
TITLE: Roots SVERIF fix 1: make the fixture generator run again (F1)
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1 of docs/sverif/report.md: `make_rows` of tools/oracle/gen_fixtures.py calls `fam.f(x, p=...)` but the family functions name the parameter `_p`, so the generator stops with a TypeError. No ignored test.
Files: tools/oracle/gen_fixtures.py or tools/oracle/problems.py, tests/fixtures/MANIFEST (sha only), tools/sverif/fresh_points.py (remove the in-memory adapter).
The regenerated fixture rows must equal the current rows apart from the date line.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the base, when `python3 tools/oracle/gen_fixtures.py --date D --out <tmp>` runs, then it exits 0.
2. Given that output, when it is compared with tests/fixtures/, then only the date line differs.
3. Given the head, when `tools/gate.sh` runs, then its last line is `GATE GREEN`.

KEY_TAIL: SVERIF-FIX-2-DEPENDENCY-RECORD
TITLE: Roots SVERIF fix 2: record the ricemath-core dependency decision (F2)
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F2: Cargo.toml has the library dependency `ricemath-core` but AGENTS.md 1.4 says `libm` only and no approval is on record. The owner decides; the row writes the decision into AGENTS.md 1.4 and PROVENANCE.md, or removes the dependency.
Files: AGENTS.md, PROVENANCE.md (and Cargo.toml, src/implicit.rs only if the owner removes it). No ignored test.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given AGENTS.md 1.4, when it is read, then it names each library dependency of Cargo.toml with its approval date.
2. Given `cargo tree --offline -e normal --depth 1`, when it runs, then each listed crate is named in AGENTS.md 1.4.
3. Given the head, when `tools/gate.sh` runs, then its last line is `GATE GREEN`.

KEY_TAIL: SVERIF-FIX-3-CHECK-REST
TITLE: Roots SVERIF fix 3: test the SKIPPED statements and binding error paths (F3, F4)
SIZE: m
DEPENDS_ON: none
TEXT:
Findings F3 and F4: the statements marked SKIPPED in docs/sverif/report.md, and the `IterationLimit` path of the pyo3 and wasm bindings. Add the tests; a failing statement becomes a new finding, not a fix.
Files: tests/sverif.rs, python/pyo3/tests/, tools/wasm-replay/, docs/sverif/report.md. No ignored test today.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given docs/sverif/report.md, when it is read, then no statement of dod.md is SKIPPED for the reason "not checked".
2. Given the pyo3 and wasm tests, when they run, then each has one call that ends with the iteration limit error.
3. Given the head, when `cargo test --offline --test sverif` runs, then every test that is not ignored passes.
4. Given the head, when `tools/gate.sh` runs, then its last line is `GATE GREEN`.
