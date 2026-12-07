# SVERIF-2 report: ricemath-roots against docs/sverif/dod.md

Base b2e7ca8e, 2026-12-07. Fresh points: `python3 tools/sverif/fresh_points.py --date 2026-12-07 --density 2`
(mpmath 1.3.0, scipy 1.16.3 installed; no download). Tests: `cargo test --offline --test sverif`: 10 passed,
0 ignored (no finding of grade C, D or F, so no ignored test; `-- --ignored` runs 0 tests). "not checked" =
SKIPPED: the 40-minute run budget did not reach the check (grouped in F4). Evidence column: test of
tests/sverif.rs, a command, or an existing test file.

Recheck 1 (row ROOTS-SVERIF-4-RECHECK-1), base 74e49e3d, 2026-12-07, after the rows ROOTS-SVERIF-FIX-1-ORACLE-REGEN,
ROOTS-SVERIF-FIX-2-DEPENDENCY-RECORD and ROOTS-SVERIF-FIX-3-CHECK-REST. `cargo test --offline --test sverif`:
29 passed, 0 failed, 0 ignored, 0.34 s. `python3 -I -c 'import mpmath'` works (mpmath 1.3.0, scipy 1.16.3), so the
other Python interpreter was not needed. The table below is the state after the recheck; "recheck" in the
evidence column marks a result that changed in this row.

| ids | result | evidence |
|---|---|---|
| D1.1, D1.2, D1.3 | yes | `pub use` lines 53-61 of src/lib.rs name all 9; sverif.rs calls each through the crate root with the spec signatures (compiles) |
| D1.4 | yes | recheck: src/float.rs:8 `pub use num_core::Float`; vendor/generated/num-core/src/float.rs implements `Float` only in the macro for `f32` and `f64` (line 94) behind `sealed::Sealed` |
| D1.5 | yes | recheck: `Float` of num_core gives `abs`, `copysign`, `sqrt`, `powf`, `log2`, `ceil`, `floor`, `next_up`, `next_down` (libm); `min`, `max`, `midpoint`, `opposite_signs` with the solver rules are crate functions in src/float.rs:49-73 (the D44 move of the trait into ricemath-core) |
| D1.12 | yes | recheck: `python3 -I -c 'import scipy.optimize._zeros_py as z; print(z.__all__)'` prints `['newton', 'bisect', 'ridder', 'brentq', 'brenth', 'toms748', 'RootResults']` (scipy 1.16.3) |
| D1.13 | SKIPPED | not checked in the recheck (doc read; R2 row 3) |
| D1.14 | yes | recheck: spec/chandrupatla.yaml:12 cites `scipy/optimize/_chandrupatla.py`; spec/expand_bracket.yaml:9 cites `scipy.optimize _bracket_root` |
| D1.16 | SKIPPED | needs the task service rows for batch and simd; this row reads no task service (R2 row 3) |
| D1.17 | yes | recheck: src/implicit.rs:59-62 `pub fn attach_derivative<T: Float, const N: usize>(root: T, residual: Dual<T, N>, slope: T)` |
| D1.20 | yes | recheck: `cargo test --offline --no-default-features --lib --test replay_guard --test catalog`: 31 + 6 + 5 passed |
| D1.6, D1.7, D1.8, D1.9 | yes | `grep pub` of src/options.rs, src/outcome.rs: fields, `converged`, `validate`; sverif.rs matches all 4 `Error` variants |
| D1.10 | yes | `grep -L 'status: implemented' spec/*.yaml` prints nothing |
| D1.11 | yes | `grep -rnE 'todo!\|unimplemented!\|panic!' src/`: 3 hits, all in `#[cfg(test)]` modules (src/outcome.rs:191, src/bisect.rs:123) |
| D1.12, D1.13, D1.14 | SKIPPED | not checked (doc reads) |
| D1.15 | yes | `grep -rni 'aberth\|broyden\|hybrd' src` finds nothing |
| D1.16, D1.17 | SKIPPED | not checked (task service rows not read) |
| D1.18 | no | F2: Cargo.toml line 30 `num_core = { package = "ricemath-core" }`; no approval in PLAN.md, AGENTS.md or PROVENANCE.md (grep finds no `ricemath-core`/`num_core`) |
| D1.19 | yes | src/lib.rs:20 `forbid(unsafe_code)` without `simd`; unsafe in src/simd/ allowed by AGENTS.md 3.4 (feature `simd`, `// SAFETY:`) |
| D1.20 | SKIPPED | not checked (`--no-default-features` run not done; `default = ["std"]` at Cargo.toml:21) |
| D1.21 | yes | Cargo.toml:7 `MIT OR Apache-2.0`, :13 `publish = false` |
| D2.1, D2.2, D2.3, D2.6 | yes | `fresh_points_f64_meet_routes_o_x_p`, `fresh_points_f32_meet_routes_o_x_p`: 6 bracketing solvers on every fresh row (well over 50 per type), routes O, X, P, 0 failures |
| D2.4 | yes | same tests: newton and halley on the fresh rows with derivatives and an x0 inside the bracket; `newton_and_halley_replay_the_fixture_routes` on the fixture rows |
| D2.5 | SKIPPED | not checked |
| D2.7 | yes | `converged_is_the_brentq_rule` (10^4 values, f64) |
| D2.8, D2.9, D2.10, D2.11, D2.12, D2.13 | SKIPPED | not checked (the default values were not compared field by field) |
| D3.1, D3.2, D3.5, D3.6, D3.7 | SKIPPED | not checked for all 9 solvers; seen for brent only (tests/brent.rs `rejects_invalid_inputs_before_evaluation`) |
| D3.3 | yes | `zero_tolerances_end_with_no_progress`, both types |
| D3.4 | yes | `bracket_order_and_reruns_give_the_same_bits`, both types |
| D3.8 | yes | `iteration_limit_with_one_iteration` (7 solvers, f64) |
| D3.9 | SKIPPED | not checked beyond tests/bracket.rs |
| D3.10 | yes | `expand_bracket_stops_before_overflow`, both types |
| D3.11 | SKIPPED | not checked |
| D3.12 | yes | `x0_outside_the_bracket_is_invalid_input`, both types |
| D3.13, D3.15, D3.16, D3.17, D3.18 | SKIPPED | not checked |
| D3.14 | yes | `signed_zero_bracket_gives_exact_zero`, 8 solvers, both types |
| D4.1, D4.2 | yes | fresh tests: closure count equals `evaluations` and fits the R12 bound per solver |
| D4.3 | yes | tests/brent.rs and the other solver tests assert 204/193 rows and totals below 9492/6156 |
| D4.5 | yes | `bracket_order_and_reruns_give_the_same_bits` |
| D4.9 | yes | fresh tests check `Tolerance => converged(lo, hi, root)` |
| D4.4, D4.6, D4.7, D4.8, D4.10, D4.11, D4.12 | SKIPPED | not checked |
| D5.1 to D5.18 | SKIPPED | F3: binding replay tests were read by grep only; see F3 |
| D6.1 to D6.9 | SKIPPED | not checked (`tools/lint/check_fn_docs.py` runs in the gate, which is green) |
| D7.1, D7.10 | yes | gate steps `check_fixtures.py`, clippy, rustfmt; gate ends `GATE GREEN` |
| D7.2 | no | F1 |
| D7.3 | yes | tools/oracle imports mpmath, scipy, numpy and problems only |
| D7.8 | yes | `grep -rn '#\[ignore' tests capi wasm` finds nothing |
| D7.4, D7.5, D7.6, D7.7, D7.9, D7.11 | SKIPPED | not checked (D7.11: every sverif test ends in under 1 s) |

## Findings

- **F1 (D7.2), grade B.** `tools/oracle/gen_fixtures.py` cannot regenerate the fixtures at the base:
  `make_rows` calls `partial(fam.f, p=p)` but `_f1` and others name the parameter `_p`. Command: the first run
  of `tools/sverif/fresh_points.py` (which calls `make_rows`) ended with
  `TypeError: _f1() got an unexpected keyword argument 'p'. Did you mean '_p'?` at gen_fixtures.py line 290.
  No crate result is wrong, so no Rust test can fail for it.
  Fixed (ROOTS-SVERIF-FIX-1-ORACLE-REGEN): `make_rows` now passes the parameters by position; the
  regenerated `problems.tsv` and `problems_f32.tsv` equal the committed rows apart from the date line, and
  `tools/sverif/fresh_points.py` no longer adapts the functions in memory.
- **F2 (D1.18), grade B.** Library dependency `ricemath-core` (Cargo.toml line 30) with no owner approval
  on record in PLAN.md, AGENTS.md or PROVENANCE.md; AGENTS.md 1.4 says `libm` only.
- **F3 (D5), grade B.** Binding error coverage by grep of the test files (`grep -c -i iteration_limit`):
  python/pyo3/tests/test_solvers.py 0, tools/wasm-replay/check-types.mjs 0, capi/tests/header.rs 0 (capi/tests/replay.rs 3,
  python/tests/test_solvers.py 2, go/roots_test.go 3, go/cgo/rootscgo_test.go 1). The other wasm and pyo3
  test files were not read, so the pyo3 and wasm `IterationLimit` path is not shown to be tested. Whether each
  binding exposes all 9 functions was not checked beyond the D5 lists of dod.md.
- **F4 (SKIPPED group), grade B.** The statements marked SKIPPED above were not checked in this run. Tools
  missing: `cargo public-api`, `cargo llvm-cov`, `cargo mutants` (not on PATH), so the API list used the
  `pub use` lines and coverage is SKIPPED.

Crate grade: B (lowest grade of F1 to F4). No statement checked gave a wrong root, a wrong error or a
missing function.

SVERIF: B 2026-12-07 b2e7ca8e
