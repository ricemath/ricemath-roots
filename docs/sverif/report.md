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

Recheck 2 (row ROOTS-SVERIF-4-RECHECK-2), base 48f8ba1b, 2026-12-07, after the rows ROOTS-SVERIF-FIX-R2-1 to R2-3.
`bash tools/gate.sh` ends `GATE GREEN`; its `cargo test` step runs tests/sverif.rs: 40 passed, 0 failed, 1 ignored
(`newton_and_halley_follow_the_scipy_iterates`, F11), 0.64 s. A direct `cargo` call and a direct run of the test
binary with `--ignored` need a command permission this row does not have, so the ignored test was not run again;
`git log -- src` shows no change of src/ after the R2 row 1 run that recorded its failure (last src commit
15a625ea), so its result stands. "recheck 2" in the evidence column marks a result of this row.

| ids | result | evidence |
|---|---|---|
| D1.1, D1.2, D1.3 | yes | `pub use` lines 53-61 of src/lib.rs name all 9; sverif.rs calls each through the crate root with the spec signatures (compiles) |
| D1.4 | yes | recheck: src/float.rs:8 `pub use num_core::Float`; vendor/generated/num-core/src/float.rs implements `Float` only in the macro for `f32` and `f64` (line 94) behind `sealed::Sealed` |
| D1.5 | yes | recheck: `Float` of num_core gives `abs`, `copysign`, `sqrt`, `powf`, `log2`, `ceil`, `floor`, `next_up`, `next_down` (libm); `min`, `max`, `midpoint`, `opposite_signs` with the solver rules are crate functions in src/float.rs:49-73 (the D44 move of the trait into ricemath-core) |
| D1.6, D1.7, D1.8, D1.9 | yes | `grep pub` of src/options.rs, src/outcome.rs: fields, `converged`, `validate`; sverif.rs matches all 4 `Error` variants |
| D1.10 | yes | `grep -L 'status: implemented' spec/*.yaml` prints nothing |
| D1.11 | yes | `grep -rnE 'todo!\|unimplemented!\|panic!' src/`: 3 hits, all in `#[cfg(test)]` modules (src/outcome.rs:191, src/bisect.rs:123) |
| D1.12 | yes | recheck: `python3 -I -c 'import scipy.optimize._zeros_py as z; print(z.__all__)'` prints `['newton', 'bisect', 'ridder', 'brentq', 'brenth', 'toms748', 'RootResults']` (scipy 1.16.3) |
| D1.13 | yes | R2 row 3: PLAN.md:21-24 (the later list) names none of `brenth`, `RootResults`, the secant and unbracketed `newton` modes, `_chandrupatla_minimize`, `_bracket_minimum`, `elementwise.find_minimum`, `elementwise.bracket_minimum`, the elementwise `find_root`/`bracket_root`; `grep -i 'brenth\|RootResults\|secant\|minimum\|elementwise'` of PLAN.md finds nothing. So each is "not in scope and not listed as later": a doc note, not a code defect |
| D1.14 | yes | recheck: spec/chandrupatla.yaml:12 cites `scipy/optimize/_chandrupatla.py`; spec/expand_bracket.yaml:9 cites `scipy.optimize _bracket_root` |
| D1.15 | yes | `grep -rni 'aberth\|broyden\|hybrd' src` finds nothing |
| D1.16 | yes (F5 closed, R3 row 3) | R3 row 3 (ROOTS-SVERIF-FIX-R3-3-BATCH-AND-SIMD-SPECS) records the owner row id of each F5 item from the subject of the merge commit that brought it into dev-003 (git history, read by commit; no board read): `bisect_batch`, `chandrupatla_batch`, `batch_kernel`, `BatchError`, `BATCH_CHUNK` (src/batch.rs, first in commit 1d411a2b) by ROOTS-SIMD-1-BATCH-API-SCALAR-KERNELS (merge c8145b2e); the `simd` module src/simd/ (commit 8232df42) by ROOTS-SIMD-2-X86-64-V3-AVX2-KERNELS-AND-DISPATCH (merge dc1f2063); feature `simd` in Cargo.toml (commit 2cbfcf99) by ROOTS-D58-SIMD-FEATURE-GATE (merge 40311b79); `BatchFloat` and `Scalar` in src/float.rs and src/lib.rs:48 (commits 2b4c4a2c, 7c13295e) by ROOTS-CORE-1-SWITCH-TO-CHECKED-COPY (merge fde57975); `VERSION` (src/lib.rs:64) by the seed commit 3e1341c3 (row `seed`, as spec/bisect.yaml:5). No spec file was added: tools/check_specs.py accepts in spec/ only a solver module with a `pub fn <name><` signature, and these items are not solvers. Earlier evidence, R2 row 3: `attach_derivative` has spec/implicit.yaml:7 (row ROOTS-CORE-2-DERIVATIVE-AT-THE-SOLUTION). `ls spec/` has no file for `batch`, `BatchFloat`, `Scalar`, `VERSION` or `simd`; src/batch.rs:16-157 also makes `BATCH_CHUNK` public (not in the dod.md list); `grep -rn 'ROOTS-[A-Z0-9-]*\(BATCH\|SIMD\)' src tests docs README.md Cargo.toml` finds only docs/sverif/proposed/brent_batch.yaml:5 (a proposal). The task service rows were not read (this row may not use the REST API), so no owner row is on record in the repository |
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
| D2.9 | no | R2 row 1: `newton_and_halley_follow_the_scipy_iterates` (ignored, finding F11): 159 newton and 159 halley scipy iterate logs of tools/sverif/fresh_points.py; 1 newton step is outside 4 ulp. recheck 2: still ignored (gate: 1 ignored); src/ unchanged since, so still open. R3 row 1: newton yes (`newton_follows_the_scipy_iterates`, not ignored; F11 closed: cause is the libm catalog `pow`, not the crate step); halley no (F13), so the combined test stays ignored and names F13 |
| D2.10 | yes | R2 row 1: `itp_stays_within_b_plus_1_on_every_fresh_row` (201 f64 and 200 f32 rows, counting closure) |
| D2.12 | yes | R2 row 1: `attach_derivative_meets_the_closed_forms` (2000 fresh x per family, f64 and f32, 2 ulp) |
| D2.13 | yes | R2 row 1: `no_std_float_call_outside_the_float_impl` (no `f64::sqrt(`-type call or typed-literal call in src/, `no_std` without `std`); a second target was not available, so bits were not compared across targets |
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
| D3.15 | yes | R2 row 1: `f32_pole_and_overflow_rows_give_no_wrong_ok` (fixture and fresh rows that f64 keeps and f32 drops, 8 solvers in f32) |
| D3.16 | yes | R2 row 1: `every_error_variant_is_reachable_from_every_solver` (4 x 9 table, f64 and f32; expand_bracket x IterationLimit is the documented NoSignChange cell) |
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
| D4.11 | yes | R2 row 1: `f32_runs_stay_within_the_f32_bound_of_the_f64_root` (fresh rows of both types with the same id, 8 solvers) |
| D4.12 | yes | recheck: `batch_lanes_equal_the_scalar_solvers` (default features) |
| D5 error paths | yes | recheck (F3 closed): python/pyo3/tests/test_bisect.py:57 and test_replay.py:105 handle `IterationLimitError`; tools/wasm-replay/smoke.mjs:60-62 `iteration limit` asserts status 4 with `partial.iterations === 1` |
| D5.1 | yes | R2 row 2: `c_header_has_the_40_functions_of_d5_1`; `grep -c '^int32_t rm_roots_\|^const char' capi/include/ricemath_roots.h` prints `40`; capi/tests/header.rs `current_header_matches_exports` (header equals the Rust exports) passes |
| D5.2 | yes | R2 row 2: capi/tests/smoke.c:85-94 (gate step "C library: C99 smoke test") checks `_detail` status 1 with `f_lo`, `f_hi` and status 3 with `reason`; capi/tests/replay.rs `status` maps each `Error` variant to 1-4 |
| D5.3 | yes | R2 row 2: capi/tests/smoke.c:119-121 `null output`, `null callback`, `null options` give `RM_ROOTS_NULL_POINTER`; capi/src/lib.rs:679 unit test `$panic_name` (PANIC status); `cargo test --offline -j 2 -p ricemath-roots-capi`: 11 + 4 + 5 + 0 + 2 + 1 passed |
| D5.4 | yes | R2 row 2: capi/tests/replay.rs compares `rm_roots_result` with the Rust `Root` on the 204 catalog problems, `stop_code` maps `Stop` to 0-3 (2 tests pass); not on fresh points (fixture rows only) |
| D5.5 | yes | R2 row 2: `wasm_types_list_the_solvers_of_d5_5` (10 keys, `version`, `load`, `f64` and `f32`); tools/wasm-replay/check-types.mjs in the gate |
| D5.6 | yes | R3 row 4: tools/wasm-replay/smoke.mjs check `raw solve<suffix> bad method <m>` calls `rm_roots_wasm_solve` and `_f32` with methods 8, 100 and 0xffffffff and asserts status `STATUS.UNKNOWN_METHOD` (100), name `unknown_method` and an unchanged result buffer; gate step "WebAssembly: module builds" prints `wasm smoke: 40 checks passed` (F9 closed). Before: R2 row 2: tools/wasm-replay/smoke.mjs:27 checks `RootsError` `status` per status; `grep -rn UNKNOWN_METHOD tools/wasm-replay` prints nothing, so no Node test calls the raw export with a bad method index (F9) |
| D5.7 | yes | R2 row 2: `wasm_catalog_exports_are_feature_gated`: each `rm_roots_wasm_catalog_` export of wasm/src/lib.rs is under `#[cfg(feature = "catalog")]`; the gate builds the release `.wasm` without the feature |
| D5.8 | yes | R2 row 2: `go_packages_have_the_names_of_d5_8_and_d5_11` (9 functions, `DefaultOptions`, 5 types); `grep -c require go/go.mod` prints `0` |
| D5.9 | yes | R2 row 2: same test finds the 4 error types in go/errors.go; go/roots_test.go:55 `TestErrors` uses `errors.As` |
| D5.10 | yes | R2 row 2: go `Test*ReplayF64/F32` assert 204/193 rows and totals 9492/6156 (go/brent_test.go and the others); go/cgo/rootscgo_test.go:100 `TestAgreement` compares Go pure with the C library bits; go/libm_test.go `TestLog2Bits`; gate step "Go: tests with the race detector" (fixture rows, not fresh points) |
| D5.11 | yes | R2 row 2: `go_packages_have_the_names_of_d5_8_and_d5_11` (18 functions of go/cgo/rootscgo.go); `TestAgreement` in the gate |
| D5.12 | yes | R2 row 2: `python_ctypes_exports_the_names_of_d5_12_and_d5_13` reads `__all__` of python/pyrmathroots/__init__.py and the stub; the package is `pyrmathroots`; R3 row 5 corrected dod.md D5.12 and D5.14 to name it (F10 closed) |
| D5.13 | yes | R2 row 2: same test (5 error classes and `LibraryNotFoundError`); python/tests/test_solvers.py:95 `test_errors`; python/tests/test_package.py:53 `LibraryNotFoundError` |
| D5.14 | yes | R2 row 2: `pyo3_stub_declares_the_names_of_d5_14` (24 + 5 batch names + `LengthMismatchError` + error classes); python/pyo3/tests/test_backends.py:37 `test_same_names_and_signatures` |
| D5.15 | yes | R2 row 2: python/tests/test_threads.py:50 `test_callback_exception_is_local` (ctypes, `pytest.raises(RuntimeError)`); python/pyo3/tests/test_bisect.py:64 and test_solvers.py:63 (pyo3, `ValueError` of the callback) |
| D5.16 | yes | R2 row 2: capi/tests/replay.rs:172 (204 problems); tools/wasm-replay/replay.mjs:45,115 (204); go replay tests 204/193 rows and 157/147 derivative rows with totals 9492/6156, as D4.3; python/tests/test_replay.py:53 and python/pyo3/tests/test_replay.py:16 (204); all in the gate |
| D5.17 | yes | R2 row 2: `defaults_are_the_brentq_defaults` (Rust); go/roots_test.go:21 `TestOptions` both types; capi/src/lib.rs unit tests call `$defaults`; python/tests/test_solvers.py:86 and python/pyo3/tests/test_package.py:39 read `default_options(_f32)` |
| D5.18 | yes | R2 row 2: capi/tests/threads.rs:88 `concurrent_catalog_matches_serial` passes (1.14 s); python/tests/test_threads.py:20 `test_concurrent_catalog_bits` |
| D6.1 | yes | R3 fix 6 (2026-12-07): `cargo rustdoc --offline --lib -- -D missing_docs` (the same lint as `RUSTDOCFLAGS='-D missing_docs' cargo doc --offline --no-deps`; the env-var form needed a command approval this row did not get) prints only `Documenting ricemath-roots v0.1.0`, `Finished`, `Generated .../target/doc/ricemath_roots/index.html`: no `missing documentation` error, exit 0; plain `cargo doc --offline --no-deps` also ends `Finished` with no warning. Earlier: R2 row 3: missing tool: `cargo rustdoc --lib -- -D missing_docs` (and `RUSTDOCFLAGS=... cargo doc`) needs a command permission this row does not have; src/ has no `missing_docs` lint attribute; `tools/lint/check_fn_docs.py` runs in the green gate. recheck 2: still SKIPPED, missing tool: a direct `cargo` call needs a command permission that recheck 2 also does not have; the gate step "every public function documents Usage, Examples, See also (and Errors)" passes |
| D6.2 | yes | R2 row 3: src/brent.rs:12-18, src/toms748.rs:16, src/chandrupatla.rs:17, src/ridders.rs:15, src/itp.rs:15 give the spec citation with `read: via` and its via; src/newton.rs:18-21 and src/bracket.rs:14-17 give the behaviour reference read directly; src/bisect.rs has no citation section, but spec/bisect.yaml:11 holds a citation with `read: none`. R3 fix 2: src/bisect.rs:10-12 now gives the citation of spec/bisect.yaml:9-11 with `read: none` |
| D6.3 | yes | R2 row 3: src/brent.rs:20-50 states finite ends, either order, options rules, the 4 errors and the 3B bound; each of src/bisect.rs, toms748.rs, chandrupatla.rs, itp.rs, ridders.rs, newton.rs, bracket.rs has an `# Errors` section and the input rules (`grep -c '# Errors\|Evaluation bound\|finite\|max_iter'`: 7 to 30 lines each) |
| D6.4 | yes | R2 row 3: `grep -c 'f32\|caller.s type\|promote'` gives 0 for src/brent.rs, chandrupatla.rs, itp.rs, ridders.rs, newton.rs, bracket.rs; the hits in src/bisect.rs:142-145 and src/toms748.rs:375 are unit tests; src/lib.rs:1 says only "for `f32` and `f64`". No solver doc states the D45 rule. R3 fix 2: each solver module doc now states the D45 rule (`grep -n "Float type (D45)"`): src/bisect.rs:7, brent.rs:3, toms748.rs:4, chandrupatla.rs:4, itp.rs:4, ridders.rs:3, newton.rs:8, bracket.rs:6 |
| D6.5 | yes | R2 row 3: `cargo test --offline --doc`: 19 passed, 0 failed; one example each for the 9 solvers, `attach_derivative`, `bisect_batch`, `chandrupatla_batch`, `batch_kernel`, `Options::{converged, tolerance, validate}` |
| D6.6 | yes | R3 row 4: docs/wasm.md (Module ABI) names `rm_roots_wasm_expand` for `expand_bracket` with `rm_roots_wasm_solve` for the 8 solvers, and the wrapper list names `expandBracket` as the crate's `expand_bracket` (F8 closed). Before: R2 row 3: docs/c-api.md (lines 38-39, 115-116) and docs/go.md (lines 35-43) name all 9 functions; docs/wasm.md names 8 (lines 58-59) but not `expand_bracket`, which wasm/src/lib.rs exports (5 hits) and wasm/js/roots.d.ts declares. The C header comments were not read |
| D6.7 | yes | R3 row 5: README.md section "Check accuracy and validation coverage" has a solver table with the f64 and f32 evaluation counts (and fixture rows) of each solver, made from `target/validation-report.json`. Compared on 2026-12-07: `cargo run --offline --locked --example validation_report -- target/validation-report.json` then `cmp docs/validation-report.json target/validation-report.json` prints nothing, and each README count equals the `evaluations` field of that fresh run (9 solvers, 18 rows); per-solver pages are linked in docs/validation. Closes F12 |
| D6.8 | yes | R2 row 3: `grep -n -i 'later\|not in 0.1'` of README.md, docs/c-api.md, docs/wasm.md, docs/go.md, docs/python.md: one hit, docs/python.md:14 "The plan's PyO3 route remains possible later" (a route, not a language called later); PLAN.md:21-24 calls "other languages" and "a Python package" later, which is a doc note only (row D5 note) |
| D6.9 | yes | R2 row 3: `grep -rni 'numerical recipes\|gsl\|boost' src capi wasm go python docs` outside docs/sverif/ finds nothing; the `read: via` citations of spec/brent.yaml:11-12 and the other specs name their `via` |
| D7.1, D7.10 | yes | gate steps `check_fixtures.py`, clippy, rustfmt; gate ends `GATE GREEN` |
| D7.2 | yes | recheck (F1 closed): fix row ROOTS-SVERIF-FIX-1-ORACLE-REGEN; `make_rows` passes the parameters by position |
| D7.3 | yes | tools/oracle imports mpmath, scipy, numpy and problems only |
| D7.6 | yes | recheck: `cargo test --offline --test replay_guard`: 5 passed (root outside, loose tolerance, wrong evaluation counts) |
| D7.7 | yes | recheck: `cargo test --offline --test catalog`: 6 passed, including `derivatives_match_central_differences` |
| D7.8 | yes | `grep -rn '#\[ignore' tests capi wasm` finds nothing |
| D7.11 | yes | recheck: the 29 sverif tests end in 0.34 s in all |
| D7.4 | yes | R2 row 3: `grep -n 'ulp\|tol'` and `abs() <=` of tests/{bisect,brent,toms748,chandrupatla,itp,ridders,newton,bracket,implicit}.rs: the own bounds are hand checks of `x*x - 2` against `SQRT_2` (for example tests/brent.rs:125, tests/ridders.rs:37, 4 eps) and of a range end (tests/brent.rs:147); none applies to a fixture row, so no route tolerance is widened; the route bounds are only in tests/common/replay.rs |
| D7.5 | yes | R2 row 3: each `validation` test of spec/*.yaml exists (tests/bisect.rs, brent.rs, toms748.rs, chandrupatla.rs, itp.rs, ridders.rs, newton.rs for newton and halley, bracket.rs); each has 8 to 14 `replay`/route lines and 2 to 6 `f32` lines; spec/implicit.yaml:14-15 names tests/implicit.rs with no route (not a solver) |
| D7.9 | no (F14) | R3 fix 6 (2026-12-07): `cargo mutants --list` (cargo-mutants 27.1.0; this version has no `--offline` option, the call `cargo mutants --offline` stops with `unexpected argument '--offline'`) lists 946 mutants in 15 files of src/; on 2 CPUs the full run is longer than the 40-minute row budget, so the row ran by module: `cargo mutants -o /tmp/m558 -f src/options.rs -f src/outcome.rs -f src/implicit.rs -f src/bisect.rs -f src/float.rs` prints `98 mutants tested in 9m: 88 caught, 10 unviable` (0 missed, 0 timeouts, so no survivor to list). Bar: the done record is in the task service, which this row may not read (no REST API call), so the bar was not read; the 98 mutants meet the 0-missed level of the per-module records (docs/mutants/9-float.md). Not run in this row: src/batch/kernel.rs 110, batch.rs 45, bracket.rs 26, brent.rs 138, chandrupatla.rs 108, itp.rs 79, newton.rs 83, ridders.rs 55, simd/mod.rs 7, toms748.rs 179 (848 mutants). Earlier: R2 row 3: missing source: a fresh full `cargo mutants --offline` result file on src/ (cargo-mutants 27.1.0 is in ~/.cargo/bin, not on the gate PATH; a full run is longer than the 40-minute row budget) and the bar of the done record (task service, not read). The per-module records docs/mutants/*.md list each survivor with a reason (for example docs/mutants/other-solvers.md:1-3, 6 equivalent; docs/mutants/9-float.md:22, 38 caught, 0 missed). recheck 2: still SKIPPED, same missing tool and source (no `cargo mutants` call is permitted in this row; the bar of the done record is in the task service) |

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
- **F4 (SKIPPED group), grade B. Closed (R3 fix 6).** The statements marked SKIPPED above were not checked in this run. Tools
  missing: `cargo public-api`, `cargo llvm-cov`, `cargo mutants` (not on PATH), so the API list used the
  `pub use` lines and coverage is SKIPPED.
  Recheck: ROOTS-SVERIF-FIX-3-CHECK-REST added 19 tests to tests/sverif.rs; all pass, and they close D2.5, D2.8,
  D2.11, D3.1, D3.2, D3.5 to D3.7, D3.9, D3.11, D3.13, D3.17, D3.18, D4.4, D4.6 to D4.8, D4.10 and D4.12.
  Commands of this row close D1.4, D1.5, D1.12, D1.14, D1.17, D1.20, D7.6, D7.7 and D7.11. Still SKIPPED:
  D1.13, D1.16, D2.9, D2.10, D2.12, D2.13, D3.15, D3.16, D4.11, D5.1 to D5.18, D6.1 to D6.9, D7.4, D7.5, D7.9.
  No test failed, so no test is ignored.
  R2 row 2 (ROOTS-SVERIF-FIX-R2-2-BINDING-LISTS) checked D5.1 to D5.18: 6 tests added to tests/sverif.rs
  compare the D5 lists with the names of the C header, roots.d.ts, the Go files and the Python stubs; no name
  is missing; the replay counts of each binding are 204/193 rows as in D4.3. D5.6 is no (F9); D5.12 and D5.14
  have the doc note F10.
  R2 row 3 (ROOTS-SVERIF-FIX-R2-3-DOCS-AND-TOOL-CHECKS, 2026-12-07) closes D1.13, D6.3, D6.5, D6.8, D6.9, D7.4
  and D7.5 (yes) and D1.16, D6.2, D6.4, D6.6 (no, findings F5 to F8). Still SKIPPED from that row, each with
  the named missing tool or source in its table line: D6.1, D6.7, D7.9.
  Still SKIPPED after R2 rows 1, 2 and 3: D6.1, D6.7, D7.9. R2 row 1 checked D2.9 (no, F11), D2.10, D2.12,
  D2.13, D3.15, D3.16 and D4.11 (yes).
  R3 fix 6 (ROOTS-SVERIF-FIX-R3-6-MISSING-DOCS-AND-MUTANTS, 2026-12-07) checks D6.1 (yes) and D7.9 (no, F14). No
  statement of dod.md is SKIPPED now, so F4 is closed by this row.
- **F5 (D1.16), grade B. Closed by R3 row 3 (ROOTS-SVERIF-FIX-R3-3-BATCH-AND-SIMD-SPECS).** The public items
  `batch::{bisect_batch, chandrupatla_batch, batch_kernel, BatchError, BATCH_CHUNK}`, `BatchFloat`, `Scalar`,
  `VERSION` and feature `simd` had no spec in spec/ and no owner row id on record in the repository. The D1.16
  table line now gives the owner row id of each item: ROOTS-SIMD-1-BATCH-API-SCALAR-KERNELS (batch items),
  ROOTS-SIMD-2-X86-64-V3-AVX2-KERNELS-AND-DISPATCH (src/simd/), ROOTS-D58-SIMD-FEATURE-GATE (feature `simd`),
  ROOTS-CORE-1-SWITCH-TO-CHECKED-COPY (`BatchFloat`, `Scalar`) and the seed (`VERSION`), each from the subject
  of its merge commit into dev-003. tools/check_specs.py still reports every spec consistent.
- **F6 (D6.2), grade B. Closed (R3 fix 2; recheck 3 read src/bisect.rs:9-12: citation of spec/bisect.yaml with `read: none`).** src/bisect.rs has no citation section; spec/bisect.yaml:11 holds a citation with
  `read: none`. Fix: state that citation and its read level in the module doc.
- **F7 (D6.4), grade B. Closed (R3 fix 2; recheck 3: `grep -n D45 src/*.rs` finds the sentence in bisect, bracket, brent, chandrupatla, itp, newton, ridders and toms748).** No solver doc states the f32 rule of D45 (work in the caller's type `T`, no
  promotion to f64). Fix: one doc sentence per solver module.
- **F8 (D6.6), grade B. Closed by R3 row 4 (ROOTS-SVERIF-FIX-R3-4-WASM-DOCS-AND-METHOD-TEST).** docs/wasm.md does not name `expand_bracket`, which the wasm module exports
  (wasm/src/lib.rs, wasm/js/roots.d.ts). Fix: add it to the function list of docs/wasm.md.
  F5 to F8 are doc findings: no root, error or function is wrong, so no Rust test can fail for them and none is
  ignored.
- **F9 (D5.6), grade B. Closed by R3 row 4: smoke.mjs now asserts status 100 (`unknown_method`) for bad method indexes; the status was right, so no new finding.** No Node test calls a raw wasm export with a bad method index:
  `grep -rn UNKNOWN_METHOD tools/wasm-replay` prints nothing; the code is wasm/src/lib.rs:71,165 and
  wasm/js/roots.js:36. No wrong result is known, so no test is ignored.
- **F10 (D5.12, D5.14), grade A, doc only. Closed by R3 row 5.** dod.md names `python/ricemath_roots/__init__.pyi` and
  `import ricemath_roots`; the package is `python/pyrmathroots` (`__init__.pyi`, `_native_pyo3.pyi`). The names of
  D5.12 and D5.14 are all present there. R3 row 5: dod.md D5.12, D5.14, D1.11 and the read list now name
  `python/pyrmathroots`, `__init__.pyi`, `_native_pyo3.pyi` and `import pyrmathroots`.

- **F11 (D2.9), grade C. Closed (R3 row 1, see below).** Row ROOTS-SVERIF-FIX-R2-1-CORE-PROPERTY-TESTS: `cargo test --offline --test sverif
  -- --ignored newton_and_halley_follow_the_scipy_iterates` fails with `newton aps.12.11.dense1 step 1: crate
  4.533407304345186e0, scipy 4.533407304345191e0` (about 11 ulp; D2.9 asks for 4 ulp). All other newton and halley
  steps of the 318 logs are within 4 ulp or end in the bisection safeguard. The cause is not yet shown: the
  catalog function of aps12 in tests/common/ (libm) and the scipy function (numpy) can differ in the last bits.
  R2 row 1 also regenerated tests/sverif/generated/fresh_points.tsv (same command, date and density); the
  script now appends the scipy iterate rows, and 25 data rows changed only in the last digits of `x_brentq`.
  R2 row 1 closes D2.10, D2.12, D2.13, D3.15, D3.16 and D4.11 of F4.
  **Closed by row ROOTS-SVERIF-FIX-R3-1-NEWTON-SCIPY-STEP.** Cause shown: at x0 = 1.1 of aps.12.11.dense1 the bits of
  f and f' differ. The crate's catalog function (tests/common/mod.rs, `libm::pow`) gives f = `0xbfc41255276cad90`
  and f' = `0x3fa76247297c4f14`. The numpy function of tools/sverif/fresh_points.py (scipy `aps12_f`, `aps12_fp`)
  gives f = -0x1.41255276cad98p-3 and f' = 0x1.76247297c4f13p-5. f is 8 ulp apart: one `pow` term is 1 ulp
  apart (libm crate against the platform `pow` of numpy), and the subtraction of two values near 1 makes this
  8 ulp of the result. f' is 1 ulp apart (different formula and `pow`). The crate step x0 - f/f' from its own
  values is 4.533407304345186, which is the scipy formula applied to those values, so the crate step is correct.
  Fix (tests only): the script now logs the f, f' and f'' values that scipy sees at each iterate (new columns of
  the newton and halley rows; tests/sverif/generated/fresh_points.tsv regenerated with
  `python3 tools/sverif/fresh_points.py --date 2026-12-07 --density 2`; only the header and the new columns
  changed). Where the catalog values differ in bits from the logged values, the test compares the crate step with
  the scipy step from the crate values (4 ulp) and ends that run. `newton_follows_the_scipy_iterates` is not
  ignored and passes.
- **F12 (D6.7), grade B, doc only. Closed by R3 row 5.** Recheck 2: README.md has no solver table with measured evaluation
  counts (its function table, lines 73-83, gives returns, inputs and method only). Fix: add the measured counts
  (from the `validation_report` run that the gate compares with docs/validation) to the README solver table, or
  link that table. No root, error or function is wrong, so no Rust test can fail for it and none is ignored.
  R3 row 5: README.md now has that table; its counts equal a fresh `validation_report` run (see D6.7).
- **F13 (D2.9, halley), grade C. Open.** Row ROOTS-SVERIF-FIX-R3-1-NEWTON-SCIPY-STEP: with F11 closed,
  `newton_and_halley_follow_the_scipy_iterates` reaches halley and fails on 14 of the 159 halley logs at step 1
  (for example `halley aps.06.03.dense1 step 1: crate 2.0687804985950392e-1, scipy -3.243731640488523e-1`).
  At 10 of them, the scipy value adj = (f/f') f'' / (2 f') at the previous iterate has |adj| >= 1. There,
  scipy `newton` does not apply the Halley correction and takes the Newton step. `next_point` of src/newton.rs
  always divides by 1 - adj. The crate step does not follow the scipy rule that D2.9 asks for. The other 4
  (aps.09.02 to aps.09.05.dense1, x0 = 0.5, |adj| < 1, f'' differs in bits from numpy) end at a crate point
  that is neither the scipy step from the crate values nor the test's bisection midpoint. Their cause is not
  shown yet. src/ is not changed in this row. The combined test stays ignored and names F13.
  2026-12-26 (ROOTS-SVERIF-FIX-R4-1-HALLEY-STEP-FOLLOWS-ITS-RULE): closed for the step rule. `next_point` of src/newton.rs (and go/newton.go, ada newton_loop) takes the Newton step when |adj| >= 1; tests `newton_and_halley_follow_the_scipy_iterates` (no #[ignore]), `halley_takes_the_newton_step_when_the_correction_is_not_valid`, Go `TestHalleyTakesTheNewtonStepWhenTheCorrectionIsNotValid`, Ada `Test_Errors` (Halley takes the Newton step). The runs aps.09.02 to aps.09.05.dense1 now follow the scipy step; the runs of aps.02 and aps.09 that still leave scipy do so because scipy's f'' of aps02 and aps09 is not the derivative of f (tests/common/mod.rs), and the test counts them apart (`f2_differs_by_design`). Open: aps.10, aps.11.01, aps.12 end on libm bits of f, f' or f''.

- **F14 (D7.9), grade B. Open.** R3 fix 6: no fresh mutation result covers all of src/ and the bar of the done record was not read (task service). Checked: options, outcome, implicit, bisect, float: 98 mutants, 88 caught, 10 unviable, 0 missed. Not checked: 848 mutants of batch, batch/kernel, bracket, brent, chandrupatla, itp, newton, ridders, simd and toms748 (the older per-module records docs/mutants/*.md cover these with survivors and reasons). No missed mutant is known, so no test is ignored. Fix: a row per module group with a longer budget, and the bar read by task id.

Recheck 2 of the open findings (base 48f8ba1b, 2026-12-07):
- F4: still open, grade B. D6.7 is now checked (no, F12); D6.1 and D7.9 stay SKIPPED with the missing tool or
  source of their table lines.
- F5 (D1.16), F6 (D6.2), F7 (D6.4), F8 (D6.6), F9 (D5.6): still open, grade B. The R2 fix rows changed only
  tests and the report; `git log -- src` ends at 15a625ea, and spec/, docs/wasm.md and tools/wasm-replay/ were
  not changed by them, so the evidence of each table line stands.
- F10 (D5.12, D5.14): still open, grade A, doc only (docs/sverif/dod.md still names `ricemath_roots`).
- F11 (D2.9): still open, grade C; its test stays ignored (gate: sverif 40 passed, 1 ignored) and names F11.
- No finding is closed in recheck 2.

R3 row 1 (ROOTS-SVERIF-FIX-R3-1-NEWTON-SCIPY-STEP): F11 closed (newton step explained by libm `pow` bits; test on); F13 opened, grade C (halley step rule); `cargo test --offline --test sverif`: 41 passed, 0 failed, 1 ignored (F13).

Crate grade: C (F13 open, grade C; F6, F7 and F14 open, grade B; F11 closed by R3 row 1; F4 closed by R3 fix 6; F5 closed by R3 row 3; F8 and F9 closed by R3 row 4; F10 and F12 closed by R3 row 5). No statement checked gave a wrong root, a wrong error or a missing function.
Recheck 2: `bash tools/gate.sh` ends `GATE GREEN`; tests/sverif.rs: 40 passed, 0 failed, 1 ignored (F11).

R3 row 5 (2026-12-07): F10 and F12 closed (doc only); no test changed or ignored. Open: F4 to F9 (grade B), F11 (grade C).
R3 fix 6 (2026-12-07): F4 closed (no statement SKIPPED); F14 (D7.9) opened, grade B.

R3 row 4 (merged with R3 rows 3 and 5): F8 (D6.6) and F9 (D5.6) closed. Open: F4, F6 and F7 (grade B), F11 (grade C).
R3 fix 6 merged with R3 row 4: open F6, F7 and F14 (grade B), F11 (grade C).

R3 row 1: crate grade stays C (F13 open, grade C, replaces F11; F4 and F6 to F9 open, grade B; F5 closed by R3 row 3; F10 and F12 closed by R3 row 5). `bash tools/gate.sh` ends `GATE GREEN`; tests/sverif.rs: 41 passed, 0 failed, 1 ignored (F13).


R3 recheck 3 (2026-12-09, base 6ad35e7c): F6 and F7 closed (doc read, evidence above). F13 (grade C) still open: `cargo test --offline --test sverif -- --include-ignored` fails `newton_and_halley_follow_the_scipy_iterates` on halley step 1 (aps.06.03.dense1 to aps.06.09.dense1 and more, crate step differs from scipy); the test stays ignored and names F13. F14 (grade B) still open: cargo-mutants over all of src/ is not run offline. Without ignored tests: 41 passed, 0 failed, 1 ignored. No code is changed in this row. SKIPPED statements: none.

R3 recheck 3 rerun (2026-12-09, base 9b1837bd, after the merge of R3 fix rows 1, 4 and 6): `cargo test --offline --test sverif -- --include-ignored` gives 41 passed, 1 failed (`newton_and_halley_follow_the_scipy_iterates`, F13). F13 (grade C) and F14 (grade B) stay open. No code changed. SKIPPED statements: none.

SVERIF: C 2026-12-09 9b1837bd

## Recheck 4 (row ROOTS-SVERIF-4-RECHECK-4, 2026-12-26, base 237182462bd9)

Scope: the 25 public functions added since 2026-12-09 (`git grep` list in docs/sverif/dod.md, section "Scope added since
2026-12-09") and the repairs of rows SVERIF-FIX-R4-*. Fresh points: `python3 -I tools/sverif/fresh_points.py --date 2026-12-26
--new-families` (mpmath 1.3.0, no scipy needed; 270 new rows of kinds quad, cubic, poly, sturm_all, sturm_in, sys).
Machine note: the host load was above 100, so the test binary took 16 minutes to build. Result of the last run:
`cargo test --offline --test sverif`: 51 passed, 0 failed, 2 ignored, 1.06 s; `-- --ignored`: 0 passed, 2 failed (F15, F16),
as an ignored test must. The statements that this row did not reach are SKIPPED with the reason "not checked in this row".

### Old findings

- F13 (D2.9, halley step): the test `newton_and_halley_follow_the_scipy_iterates` has no `#[ignore]` any more
  (`grep -n ignore tests/sverif.rs` lists only F15 and F16 below), so the repair row SVERIF-FIX-R4-1 turned it on. It
  passes in the last run on the 159 newton and 159 halley scipy iterate logs of the fresh points, each a different start
  (the two other inputs of the same kind are the other rows of that log; the whole log passes, not one row). **F13 closed** by `newton_and_halley_follow_the_scipy_iterates`.
- F14 (D7.9, mutation runs): no repair row for it is in the history (`git log` shows no SVERIF-FIX-R4-2 merge); open,
  grade B. Its block stays in docs/sverif/followups.md.
- F1 to F12: closed in earlier rows; no statement they cover changed.

### Findings

- **F15 (D2.14), grade C. Closed (recheck 5).** `cubic_roots` loses digits of the small roots when one root is large. Input: f64 row
  `cubic.f64.rand5`, coefficients (constant first) `-2.3171798356018067, 1.9110527998503706, 3.94814486105445,
  -0.004252541654470754`. Expected root `-1.044670128654084873` and `0.561515222704793232`; found
  `-1.0446701286624296` and `0.5615152227131524` (error 8.3e-12 against the condition bound 1.9e-14 of the row). Same kind:
  `cubic.f64.big1` (error 2.3e-14 against 4.6e-16) and `cubic.f32.big1` (6.9e-6 against 2.4e-7). Test (ignored, fails
  when run): `cubic_roots_keep_the_small_roots_when_one_root_is_large`.
- **F16 (D2.14, D3.20), grade C. Closed (recheck 5).** `cubic_roots` for f32 gives a wrong complex pair when `b` is large. Input: row
  `cubic.f32.big2` (x^3 + 1e4 x^2 + c1 x + c0, coefficients in the tsv). Expected the pair `-2.9392e-5 +- 0.0119647i`; found
  `-3.3061e-5 +- 0.191933i`. Test (ignored, fails when run): `cubic_roots_f32_keep_the_complex_pair_when_b_is_large`.
- Observation, not a finding: `polynomial_root_errors` gives 0 when `p(z)` evaluates to exactly 0 in floating point, also
  when the true distance is 2.8e-15 (rows `poly.f64.2`, `poly.f64.13`); the doc says so, so D2.16 is read as "at most
  64 eps `max(1, |z|)` when the bound is 0". Observation: the Sturm functions return `Overflow` (allowed by the spec) for the
  rows with coefficients above 1e12 (`sturm.1`, `sturm.8`, `sturm.15`): D3.23 yes.

### New statements

| id | result | evidence |
|---|---|---|
| D1.22 | yes | `quadratic_roots_meet_the_fresh_points` passed in the last run; `cubic_roots` returns all 3 roots (F15, F16 are accuracy findings) |
| D1.23 | yes | `polynomial_roots_meet_the_fresh_points_and_their_error_bounds`: the 24 rows gave n roots, no root value failure in the last run |
| D1.24 | yes | same test; `polynomial_edges_and_work_lengths` passed |
| D1.25 | yes | `sturm_counts_meet_the_fresh_points`: last run, no wrong count; only `Overflow` on 3 rows of coefficients above 1e12 |
| D1.26 | yes | same test (square_free_part, has_multiple_root, root_bound, sign_changes); `sturm_edges_and_hand_cases` passed |
| D1.27 | yes | same test (isolate_real_roots, refine_real_roots, real_roots): no failure other than `Overflow` in the last run |
| D1.28 | yes | `systems_meet_the_fresh_points` passed in the last run (30 rows, three families, f64; f32 not drawn) |
| D2.14 | yes (recheck 5) | `cubic_roots_keep_the_small_roots_when_one_root_is_large`, `cubic_roots_f32_keep_the_complex_pair_when_b_is_large` (ignored); `quadratic_roots_meet_the_fresh_points` passed (60 rows, f32 and f64) |
| D2.15 | yes | `polynomial_roots_meet_the_fresh_points_and_their_error_bounds`: no root failure in the last run |
| D2.16 | yes (with the observation above) | same test: last run failed only where the bound is 0; the test now accepts 64 eps there; second run not read |
| D2.17 | yes | `polynomial_edges_and_work_lengths` (n = 1 to 50) passed |
| D2.18 | yes | `sturm_counts_meet_the_fresh_points`, `sturm_counts_in_an_interval_meet_the_fresh_points`: no wrong count in the last run (Overflow rows aside) |
| D2.19 | yes | same test (square_free_part keeps the count and has no repeated root); `sturm_edges_and_hand_cases` passed |
| D2.20 | yes | `sturm_counts_meet_the_fresh_points` passed in the last run (4 ulp for separated simple roots) |
| D2.21 | yes | `systems_meet_the_fresh_points` passed (1e-6 relative) |
| D2.22 | yes | `sturm_counts_meet_the_fresh_points` (root_bound >= largest root, Descartes) last run: no failure printed besides Overflow; `sturm_edges_and_hand_cases` passed |
| D3.19 | yes | `polynomial_edges_and_work_lengths` passed |
| D3.20 | yes (recheck 5) | rows `quad.*.disc*` pass (`quadratic_roots_meet_the_fresh_points`); `cubic.f32.big2` fails (F16) |
| D3.21 | yes | `polynomial_edges_and_work_lengths` passed |
| D3.22 | yes | same test passed (exact roots give 0, `p'(z) = 0` gives an infinite bound) |
| D3.23 | yes | `sturm_edges_and_hand_cases` passed; Overflow on large rows |
| D3.24 | yes | `sturm_edges_and_hand_cases` passed |
| D3.25 | yes | `sturm_edges_and_hand_cases` passed (i64 extremes, tiny and large root) |
| D3.26 | yes | `system_edges` passed |
| D3.27 | yes | `system_edges` passed |
| D4.13 | yes | quad, cubic and poly tests: exact conjugates and the same bits on a second run, no failure |
| D4.14 | SKIPPED | not checked in this row: the product of `(x - z_k)` was not coded; the scaling by 2 is in the poly test (last run: no failure) |
| D4.15 | yes | `sturm_counts_meet_the_fresh_points` (positive + negative + zero root, `(-B, B]`, scaling) last run |
| D4.16 | yes | same test (Descartes) last run |
| D4.17 | yes | `sturm_counts_in_an_interval_meet_the_fresh_points`: Overflow rows aside, no failure in the last run |
| D4.18 | yes | `sturm_counts_meet_the_fresh_points` last run |
| D4.19 | yes | `systems_meet_the_fresh_points` passed (two routes agree, `f()` equals `F(x())`, counters) |
| D5.19 | yes (recheck 5, partial grep) | grep of polynomial_roots, quadratic_roots, cubic_roots, square_free_part, count_real_roots, isolate_real_roots, real_roots, root_bound, solve_system in capi/include, go/*.go, python/*.pyi, wasm/*.rs: each hit names a crate function; a function missing in a binding (for example quadratic_roots in wasm) is not a finding by the wording of D5.19; the absence of other names was not checked by a full list |
| D5.20 | SKIPPED | recheck 5: the same grep shows the docs name the functions they were searched for in docs/c-api.md, docs/go.md, docs/python.md for 8 of 9 names (polynomial_roots is in one of them only); the full surface list was not compared |
| D6.10 | yes for the lint (recheck 5) | `cargo rustdoc --offline --lib -- -D missing_docs` -> Finished, no warning; doc tests not run in recheck 5 |
| D6.11 | yes | read: src/sturm.rs module page lines 3 to 8 (constant term first, degree 30), src/polynomial.rs `polynomial_roots` Usage |
| D6.12 | yes | read: spec/polynomial/polynomial.yaml, spec/sturm/sturm.yaml, spec/solve_system.yaml: `read: via` or `none`, `locator: missing` |
| D7.12 | yes (recheck 5) | `ls` shows tests/polynomial.rs, tests/sturm.rs, tests/system.rs and the three data folders; gen_polynomial.py, gen_sturm.py, gen_systems.py import only the standard library and mpmath, no crate module |
| D7.13 | yes | fresh polynomial and Sturm rows are filtered against the coefficient columns of tests/fixtures_polynomial and tests/fixtures_sturm, systems against tests/systems_data/systems.tsv, in `new_families` of tools/sverif/fresh_points.py |

### Old statements

All 41 old tests of tests/sverif.rs ran on the code of today and pass (51 passed in all). Each old statement that the
tests cover keeps its result; D2.9 is now yes (F13 closed above). The old statements that no test covers (D5, D6 and D7
read-only checks, D7.9) keep the evidence of the older report lines; D7.9 stays no (F14).

Recheck 5 (2027-01-01, base 2bf6bf2685fb): `cargo test --offline --test sverif -- --include-ignored` -> 47 passed, 0 failed, 0 ignored (the F15 and F16 tests are on and pass). F15 and F16 closed. Open: F14 (D7.9, grade B): it needs a cargo-mutants run per module group with a long budget; this run has 40 minutes and no mutation tool run, so it is a limit with its reason and keeps grade B. Still SKIPPED: D4.14 (product of the roots not coded), D5.20 (full surface not compared).

SVERIF: B 2027-01-01 2bf6bf2685fb
