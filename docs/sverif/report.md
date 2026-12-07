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
evidence column marks a result that changed in this row. A row still SKIPPED names the R2 follow-up row of
docs/sverif/followups.md that checks it.

| ids | result | evidence |
|---|---|---|
| D1.1, D1.2, D1.3 | yes | `pub use` lines 53-61 of src/lib.rs name all 9; sverif.rs calls each through the crate root with the spec signatures (compiles) |
| D1.4 | yes | recheck: src/float.rs:8 `pub use num_core::Float`; vendor/generated/num-core/src/float.rs implements `Float` only in the macro for `f32` and `f64` (line 94) behind `sealed::Sealed` |
| D1.5 | yes | recheck: `Float` of num_core gives `abs`, `copysign`, `sqrt`, `powf`, `log2`, `ceil`, `floor`, `next_up`, `next_down` (libm); `min`, `max`, `midpoint`, `opposite_signs` with the solver rules are crate functions in src/float.rs:49-73 (the D44 move of the trait into ricemath-core) |
| D1.6, D1.7, D1.8, D1.9 | yes | `grep pub` of src/options.rs, src/outcome.rs: fields, `converged`, `validate`; sverif.rs matches all 4 `Error` variants |
| D1.10 | yes | `grep -L 'status: implemented' spec/*.yaml` prints nothing |
| D1.11 | yes | `grep -rnE 'todo!\|unimplemented!\|panic!' src/`: 3 hits, all in `#[cfg(test)]` modules (src/outcome.rs:191, src/bisect.rs:123) |
| D1.12 | yes | recheck: `python3 -I -c 'import scipy.optimize._zeros_py as z; print(z.__all__)'` prints `['newton', 'bisect', 'ridder', 'brentq', 'brenth', 'toms748', 'RootResults']` (scipy 1.16.3) |
| D1.13 | SKIPPED | not reached in the recheck (doc read; R2 row 3) |
| D1.14 | yes | recheck: spec/chandrupatla.yaml:12 cites `scipy/optimize/_chandrupatla.py`; spec/expand_bracket.yaml:9 cites `scipy.optimize _bracket_root` |
| D1.15 | yes | `grep -rni 'aberth\|broyden\|hybrd' src` finds nothing |
| D1.16 | SKIPPED | needs the task service rows for batch and simd; this row reads no task service (R2 row 3) |
| D1.17 | yes | recheck: src/implicit.rs:59-62 `pub fn attach_derivative<T: Float, const N: usize>(root: T, residual: Dual<T, N>, slope: T)` |
| D1.18 | yes | recheck (F2 closed): AGENTS.md:15-18 names `libm` (2026-11-28) and `ricemath-core` as `num_core` (owner decision D44, 2026-12-01); PROVENANCE.md:18-19 has both rows; Cargo.toml:26-31 cites them |
| D1.19 | yes | src/lib.rs:20 `forbid(unsafe_code)` without `simd`; unsafe in src/simd/ allowed by AGENTS.md 3.4 (feature `simd`, `// SAFETY:`) |
| D1.20 | yes | recheck: `cargo test --offline --no-default-features --lib --test replay_guard --test catalog`: 31 + 6 + 5 passed; `default = ["std"]` in Cargo.toml |
| D1.21 | yes | Cargo.toml:7 `MIT OR Apache-2.0`, :13 `publish = false` |
| D2.1, D2.2, D2.3, D2.6 | yes | `fresh_points_f64_meet_routes_o_x_p`, `fresh_points_f32_meet_routes_o_x_p`: 6 bracketing solvers on every fresh row (well over 50 per type), routes O, X, P, 0 failures |
| D2.4 | yes | same tests: newton and halley on the fresh rows with derivatives and an x0 inside the bracket; `newton_and_halley_replay_the_fixture_routes` on the fixture rows |
| D2.5 | yes | recheck: `bisect_on_the_expanded_bracket_finds_the_root` |
| D2.7 | yes | `converged_is_the_brentq_rule` (10^4 values, f64) |
| D2.8 | yes | recheck: `defaults_are_the_brentq_defaults`, both types |
| D2.11 | yes | recheck: `expand_bracket_grows_by_the_factor`, both types |
| D2.9, D2.10, D2.12, D2.13 | SKIPPED | not reached in the recheck: scipy iterate log (D2.9), ITP B + 1 bound (D2.10), implicit closed forms (D2.12), second target (D2.13; `grep` of src finds `.sqrt()` only on `T: Float`, which is libm) (R2 row 1) |
| D3.1 | yes | recheck: `non_finite_ends_are_invalid_input_before_evaluation` |
| D3.2 | yes | recheck: `bad_options_are_invalid_input` |
| D3.3 | yes | `zero_tolerances_end_with_no_progress`, both types |
| D3.4 | yes | `bracket_order_and_reruns_give_the_same_bits`, both types |
| D3.5 | yes | recheck: `same_sign_ends_give_no_sign_change_with_ordered_ends` |
| D3.6 | yes | recheck: `zero_at_an_end_gives_exact_zero` |
| D3.7 | yes | recheck: `non_finite_value_inside_names_its_x` |
| D3.8 | yes | `iteration_limit_with_one_iteration` (7 solvers, f64); recheck: `halley_reaches_the_iteration_limit` |
| D3.9 | yes | recheck: `expand_bracket_rejects_bad_factor_and_ends_with_no_sign_change` |
| D3.10 | yes | `expand_bracket_stops_before_overflow`, both types |
| D3.11 | yes | recheck: `newton_and_halley_survive_a_flat_start` |
| D3.12 | yes | `x0_outside_the_bracket_is_invalid_input`, both types |
| D3.13 | yes | recheck: `subnormal_and_full_range_brackets` |
| D3.14 | yes | `signed_zero_bracket_gives_exact_zero`, 8 solvers, both types |
| D3.15, D3.16 | SKIPPED | not reached in the recheck: f32 pole kinds (D3.15), the full 4 x 9 error table (D3.16) (R2 row 1) |
| D3.17 | yes | recheck: `attach_derivative_refuses_a_bad_slope` |
| D3.18 | yes | recheck: `no_solver_panics_on_random_inputs` |
| D4.1, D4.2 | yes | fresh tests: closure count equals `evaluations` and fits the R12 bound per solver |
| D4.3 | yes | tests/brent.rs and the other solver tests assert 204/193 rows and totals below 9492/6156 |
| D4.4 | yes | recheck: `final_bracket_is_inside_and_holds_the_sign_change` |
| D4.5 | yes | `bracket_order_and_reruns_give_the_same_bits` |
| D4.6, D4.7 | yes | recheck: `odd_and_sign_symmetry_keep_the_root` |
| D4.8 | yes | recheck: `tighter_tolerance_is_never_worse` |
| D4.9 | yes | fresh tests check `Tolerance => converged(lo, hi, root)` |
| D4.10 | yes | recheck: `next_up_and_next_down_round_trip` |
| D4.11 | SKIPPED | not reached in the recheck (paired f32/f64 runs; R2 row 1) |
| D4.12 | yes | recheck: `batch_lanes_equal_the_scalar_solvers` (default features) |
| D5 error paths | yes | recheck (F3 closed): python/pyo3/tests/test_bisect.py:57 and test_replay.py:105 handle `IterationLimitError`; tools/wasm-replay/smoke.mjs:60-62 `iteration limit` asserts status 4 with `partial.iterations === 1` |
| D5.1 | yes | R2 row 2: `c_header_has_the_40_functions_of_d5_1`; `grep -c '^int32_t rm_roots_\|^const char' capi/include/ricemath_roots.h` prints `40`; capi/tests/header.rs `current_header_matches_exports` (header equals the Rust exports) passes |
| D5.2 | yes | R2 row 2: capi/tests/smoke.c:85-94 (gate step "C library: C99 smoke test") checks `_detail` status 1 with `f_lo`, `f_hi` and status 3 with `reason`; capi/tests/replay.rs `status` maps each `Error` variant to 1-4 |
| D5.3 | yes | R2 row 2: capi/tests/smoke.c:119-121 `null output`, `null callback`, `null options` give `RM_ROOTS_NULL_POINTER`; capi/src/lib.rs:679 unit test `$panic_name` (PANIC status); `cargo test --offline -j 2 -p ricemath-roots-capi`: 11 + 4 + 5 + 0 + 2 + 1 passed |
| D5.4 | yes | R2 row 2: capi/tests/replay.rs compares `rm_roots_result` with the Rust `Root` on the 204 catalog problems, `stop_code` maps `Stop` to 0-3 (2 tests pass); not on fresh points (fixture rows only) |
| D5.5 | yes | R2 row 2: `wasm_types_list_the_solvers_of_d5_5` (10 keys, `version`, `load`, `f64` and `f32`); tools/wasm-replay/check-types.mjs in the gate |
| D5.6 | no | R2 row 2: tools/wasm-replay/smoke.mjs:27 checks `RootsError` `status` per status; `grep -rn UNKNOWN_METHOD tools/wasm-replay` prints nothing, so no Node test calls the raw export with a bad method index (F5) |
| D5.7 | yes | R2 row 2: `wasm_catalog_exports_are_feature_gated`: each `rm_roots_wasm_catalog_` export of wasm/src/lib.rs is under `#[cfg(feature = "catalog")]`; the gate builds the release `.wasm` without the feature |
| D5.8 | yes | R2 row 2: `go_packages_have_the_names_of_d5_8_and_d5_11` (9 functions, `DefaultOptions`, 5 types); `grep -c require go/go.mod` prints `0` |
| D5.9 | yes | R2 row 2: same test finds the 4 error types in go/errors.go; go/roots_test.go:55 `TestErrors` uses `errors.As` |
| D5.10 | yes | R2 row 2: go `Test*ReplayF64/F32` assert 204/193 rows and totals 9492/6156 (go/brent_test.go and the others); go/cgo/rootscgo_test.go:100 `TestAgreement` compares Go pure with the C library bits; go/libm_test.go `TestLog2Bits`; gate step "Go: tests with the race detector" (fixture rows, not fresh points) |
| D5.11 | yes | R2 row 2: `go_packages_have_the_names_of_d5_8_and_d5_11` (18 functions of go/cgo/rootscgo.go); `TestAgreement` in the gate |
| D5.12 | yes | R2 row 2: `python_ctypes_exports_the_names_of_d5_12_and_d5_13` reads `__all__` of python/pyrmroots/__init__.py and the stub; the package is `pyrmroots`, not the `ricemath_roots` of dod.md (F6) |
| D5.13 | yes | R2 row 2: same test (5 error classes and `LibraryNotFoundError`); python/tests/test_solvers.py:95 `test_errors`; python/tests/test_package.py:53 `LibraryNotFoundError` |
| D5.14 | yes | R2 row 2: `pyo3_stub_declares_the_names_of_d5_14` (24 + 5 batch names + `LengthMismatchError` + error classes); python/pyo3/tests/test_backends.py:37 `test_same_names_and_signatures` |
| D5.15 | yes | R2 row 2: python/tests/test_threads.py:50 `test_callback_exception_is_local` (ctypes, `pytest.raises(RuntimeError)`); python/pyo3/tests/test_bisect.py:64 and test_solvers.py:63 (pyo3, `ValueError` of the callback) |
| D5.16 | yes | R2 row 2: capi/tests/replay.rs:172 (204 problems); tools/wasm-replay/replay.mjs:45,115 (204); go replay tests 204/193 rows and 157/147 derivative rows with totals 9492/6156, as D4.3; python/tests/test_replay.py:53 and python/pyo3/tests/test_replay.py:16 (204); all in the gate |
| D5.17 | yes | R2 row 2: `defaults_are_the_brentq_defaults` (Rust); go/roots_test.go:21 `TestOptions` both types; capi/src/lib.rs unit tests call `$defaults`; python/tests/test_solvers.py:86 and python/pyo3/tests/test_package.py:39 read `default_options(_f32)` |
| D5.18 | yes | R2 row 2: capi/tests/threads.rs:88 `concurrent_catalog_matches_serial` passes (1.14 s); python/tests/test_threads.py:20 `test_concurrent_catalog_bits` |
| D6.1 to D6.9 | SKIPPED | not reached in the recheck (`tools/lint/check_fn_docs.py` runs in the gate, which is green; R2 row 3) |
| D7.1, D7.10 | yes | gate steps `check_fixtures.py`, clippy, rustfmt; gate ends `GATE GREEN` |
| D7.2 | yes | recheck (F1 closed): fix row ROOTS-SVERIF-FIX-1-ORACLE-REGEN; `make_rows` passes the parameters by position |
| D7.3 | yes | tools/oracle imports mpmath, scipy, numpy and problems only |
| D7.6 | yes | recheck: `cargo test --offline --test replay_guard`: 5 passed (root outside, loose tolerance, wrong evaluation counts) |
| D7.7 | yes | recheck: `cargo test --offline --test catalog`: 6 passed, including `derivatives_match_central_differences` |
| D7.8 | yes | `grep -rn '#\[ignore' tests capi wasm` finds nothing |
| D7.11 | yes | recheck: the 29 sverif tests end in 0.34 s in all |
| D7.4, D7.5, D7.9 | SKIPPED | not reached in the recheck: grep per solver test (D7.4, D7.5); `cargo mutants --offline` run is longer than the row budget (D7.9) (R2 row 3) |

## Findings

- **F1 (D7.2), grade B. Closed.** `tools/oracle/gen_fixtures.py` cannot regenerate the fixtures at the base:
  `make_rows` calls `partial(fam.f, p=p)` but `_f1` and others name the parameter `_p`. Command: the first run
  of `tools/sverif/fresh_points.py` (which calls `make_rows`) ended with
  `TypeError: _f1() got an unexpected keyword argument 'p'. Did you mean '_p'?` at gen_fixtures.py line 290.
  No crate result is wrong, so no Rust test can fail for it.
  Fixed (ROOTS-SVERIF-FIX-1-ORACLE-REGEN): `make_rows` now passes the parameters by position; the
  regenerated `problems.tsv` and `problems_f32.tsv` equal the committed rows apart from the date line, and
  `tools/sverif/fresh_points.py` no longer adapts the functions in memory.
- **F2 (D1.18), grade B. Closed.** Library dependency `ricemath-core` (Cargo.toml line 30) with no owner approval
  on record in PLAN.md, AGENTS.md or PROVENANCE.md; AGENTS.md 1.4 says `libm` only.
  Evidence of the recheck (ROOTS-SVERIF-FIX-2-DEPENDENCY-RECORD): AGENTS.md:15-18 names `libm` (approved
  2026-11-28) and `ricemath-core` as `num_core` (owner decision D44, 2026-12-01); PROVENANCE.md:18-19 lists both.
- **F3 (D5), grade B. Closed.** Binding error coverage by grep of the test files (`grep -c -i iteration_limit`):
  python/pyo3/tests/test_solvers.py 0, tools/wasm-replay/check-types.mjs 0, capi/tests/header.rs 0 (capi/tests/replay.rs 3,
  python/tests/test_solvers.py 2, go/roots_test.go 3, go/cgo/rootscgo_test.go 1). The other wasm and pyo3
  test files were not read, so the pyo3 and wasm `IterationLimit` path is not shown to be tested. Whether each
  binding exposes all 9 functions was not checked beyond the D5 lists of dod.md.
  Evidence of the recheck: python/pyo3/tests/test_bisect.py:57 checks the fields of `IterationLimitError`,
  python/pyo3/tests/test_replay.py:105 catches it in the replay; tools/wasm-replay/smoke.mjs:60-62 runs
  `bisect` with `maxIter: 1` and asserts status 4 with `partial.iterations === 1`. The function lists of D5 move
  to F4.
- **F4 (SKIPPED group), grade B. Open.** The statements marked SKIPPED above were not checked in this run. Tools
  missing: `cargo public-api`, `cargo llvm-cov`, `cargo mutants` (not on PATH), so the API list used the
  `pub use` lines and coverage is SKIPPED.
  Recheck: ROOTS-SVERIF-FIX-3-CHECK-REST added 19 tests to tests/sverif.rs; all pass, and they close D2.5, D2.8,
  D2.11, D3.1, D3.2, D3.5 to D3.7, D3.9, D3.11, D3.13, D3.17, D3.18, D4.4, D4.6 to D4.8, D4.10 and D4.12.
  Commands of this row close D1.4, D1.5, D1.12, D1.14, D1.17, D1.20, D7.6, D7.7 and D7.11. Still SKIPPED:
  D1.13, D1.16, D2.9, D2.10, D2.12, D2.13, D3.15, D3.16, D4.11, D5.1 to D5.18, D6.1 to D6.9, D7.4, D7.5, D7.9.
  No test failed, so no test is ignored.
  R2 row 2 (ROOTS-SVERIF-FIX-R2-2-BINDING-LISTS) checked D5.1 to D5.18: 6 tests added to tests/sverif.rs
  compare the D5 lists with the names of the C header, roots.d.ts, the Go files and the Python stubs; no name
  is missing; the replay counts of each binding are 204/193 rows as in D4.3. D5.6 is no (F5). Still SKIPPED:
  D1.13, D1.16, D2.9, D2.10, D2.12, D2.13, D3.15, D3.16, D4.11, D6.1 to D6.9, D7.4, D7.5, D7.9.
- **F5 (D5.6), grade B. Open.** No Node test calls a raw wasm export with a bad method index:
  `grep -rn UNKNOWN_METHOD tools/wasm-replay` prints nothing; the code is wasm/src/lib.rs:71,165 and
  wasm/js/roots.js:36. No wrong result is known, so no test is ignored.
- **F6 (D5.12, D5.14), grade A, doc only. Open.** dod.md names `python/ricemath_roots/__init__.pyi` and
  `import ricemath_roots`; the package is `python/pyrmroots` (`__init__.pyi`, `_native_pyo3.pyi`). The names of
  D5.12 and D5.14 are all present there.

Crate grade: B (F4 and F5 open, grade B). No statement checked gave a wrong root, a wrong error or a missing function.
R2 row 2: `cargo test --offline --test sverif`: 35 passed, 0 failed, 0 ignored.

SVERIF: B 2026-12-07 74e49e3d
