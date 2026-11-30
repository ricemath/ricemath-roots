# PLAN: ricemath-roots

Status 2026-11-29: repository seeded (shared API, bisection, test problem catalog, oracle and fixtures, gate).
Rows ROOTS-* below are drafted for the SkyBuild project of this repository. Nothing is published. Plan source:
the owner's `ricemathplan` directory (domains/num-numerics-core.md row NUM-3, 17-quick-wins.md QW7,
08-owner-decisions.md).

## Scope of release 0.1

One-dimensional root finding for `f32` and `f64`:

- Bracketing solvers: bisection (seed), Brent (Brent 1973, the form of scipy `brentq`), TOMS 748 (Alefeld,
  Potra and Shi 1995), Chandrupatla (1997), ITP (Oliveira and Takahashi 2020), Ridders (1979).
- Derivative solvers with a bracket safeguard: Newton and Halley. A step is refused and replaced by bisection
  when it leaves the bracket or does not shrink it.
- A helper that expands an interval until it has a sign change.

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math through
`libm`; `no_std` with the default feature `std`; no unsafe code; `publish = false` until the owner publishes.

Later, not in 0.1: polynomial roots (Aberth-Ehrlich, companion matrix), systems of equations
(multidimensional Newton, Broyden, Powell hybrid from MINPACK), complex roots, a Python package (its own
repository, per D25), other languages, the platform matrix of the owner decision of 2026-11-28 (a
row of its own after 0.1).

## Design points

| # | Point |
|---|---|
| R1 | A sealed trait `Float`, implemented for `f32` and `f64` only. It has the constants and operations that the solvers need (`abs`, `copysign`, `sqrt`, `powf`, `log2`, `ceil`, `floor`, `min`, `max`, `next_up`, `next_down`, `midpoint`, `opposite_signs`, conversions). `sqrt`, `powf`, `log2`, `ceil`, `floor`, `copysign` go through `libm`. `next_up`/`next_down` are written on the bits (the std methods need Rust 1.86; MSRV is 1.85). |
| R2 | A solver takes `f: FnMut(T) -> T` and the bracket `a, b` in either order. Newton takes `FnMut(T) -> (T, T)`, Halley `FnMut(T) -> (T, T, T)`, and a start `x0` inside the bracket. One call of the closure is one evaluation. |
| R3 | `Options { xtol, rtol, max_iter }`, public fields, `#[non_exhaustive]`, defaults of scipy `brentq`: `xtol = 2e-12`, `rtol = 4 * EPSILON` of the type, `max_iter = 100`. Termination rule `|b - a| <= xtol + rtol * |x|` (`Options::converged`), the rule of scipy `brentq` (it compares half widths). `validate`: tolerances finite and at least 0, `max_iter` at least 1. `xtol = rtol = 0` is allowed: the run then ends with `Stop::NoProgress`. |
| R4 | `Root { root, value, bracket: (lo, hi), iterations, evaluations, stop }`; `Stop` is `ExactZero`, `Tolerance` or `NoProgress` (the bracket ends are neighbouring floats). `value` is `f(root)` as computed in the run. |
| R5 | `Bracket { lo, hi, f_lo, f_hi, evaluations }` is the result of the interval expansion. |
| R6 | `Error` is `NoSignChange { lo, hi, f_lo, f_hi }`, `NonFiniteValue { x, value }` (NaN or infinite function value), `InvalidInput { reason }` (bad options, non-finite bracket end, bad factor), `IterationLimit { best, bracket, iterations, evaluations }`. `Display` and `core::error::Error` are implemented. |
| R7 | One public module per solver (`bisect`, `brent`, `toms748`, `chandrupatla`, `itp`, `ridders`, `newton`, `bracket`), declared in the seed; a stub holds only its doc (method, citation, row, signature). Only `bisect` is re-exported at the crate root now; the last row adds the root re-exports of the other solvers, so no solver row edits `src/lib.rs`. Crate-internal helpers `outcome::start` (options check, ordering, end values, sign change, zero at an end) and `outcome::eval` (counts and rejects non-finite values) are shared by the bracketing solvers. |
| R8 | Test problems: the 204 fixed problems of scipy 1.16.3 `_tstutils.py` (5 "original", 154 Alefeld-Potra-Shi, 45 Chandrupatla). The random problem `f6` is left out. The Rust catalog (`tests/common/mod.rs`, f64 with `libm`) and the Python catalog (`tools/oracle/problems.py`, mpmath) hold the same rows; the replay helper checks that the catalog matches the fixture (family, parameters, bracket bits, x0). |
| R9 | f32 rows: the bracket and x0 rounded to f32; the function is computed in f64 and rounded to f32. 11 rows are dropped (generator decision, listed in the file header): the ten aps02 brackets round to a pole, and fun4.5 overflows f32 at its ends. 193 f32 rows. |
| R10 | Route O: bisection in mpmath at 60 digits with a sign check around the root. The `halfwidth` h of a row is the distance from the root within which the float code can give a wrong sign or an exact 0 (`|f| <= max(64 * 2^-52 * scale, U)` or a flat zone of the code; U = 2^-1074 for f64, 2^-150 for f32). Route X: scipy `brentq` and `toms748` on scipy's own functions at `xtol = 5e-324`, `rtol = 4 eps`. The generator checks route X against route O. |
| R11 | Route checks of the replay helper (exact text in `tests/common/replay.rs`): P is the bracket rule of the stop reason plus `lo <= root <= hi` and `value == f(root)`; O is `|x - r| <= w + h + 2 ulp`; X is `|x - y| <= w + 2h + 8 eps |y| + 2 ulp`; the evaluations counted by the probe must equal `Root::evaluations` and stay under the caller's bound. `tests/replay_guard.rs` proves that the helper rejects broken results. |
| R12 | Evaluation bounds (per row, `B = 2 + ceil(log2(|b - a| / xtol))`, the bisection bound): bisection B; ITP B + 1; Ridders 2B; Brent, TOMS 748, Chandrupatla 3B; Newton and Halley 2B + 1; expansion 2 + 2 * steps. Bisection with the defaults uses 9492 evaluations over the 204 f64 rows (6156 over the 193 f32 rows); each faster solver must use fewer in total. |
| R13 | Derivatives (for Newton and Halley) exist in the catalog for the "original" f1-f3 and the aps families (scipy gives none for the Chandrupatla problems). They are written from the formulas; `tests/catalog.rs` checks them by central differences. Finding: the second derivatives of aps02 and aps09 in scipy's `_tstutils.py` are not the derivatives of the functions (aps02: sign; aps09: a factor n). |
| R14 | No dev-dependency. `tests/common/mod.rs` switches off `dead_code` for itself only (each test binary uses part of it). The fixture files are TSV with shortest round-trip decimal text (`repr` in Python, read back exactly by Rust). |

## Rows

| Row | Content | Depends on |
|---|---|---|
| seed | Shared API, bisection, catalog, oracle, fixtures, specs, gate | - |
| ROOTS-BRENT-SOLVER | `brent::brent` | - |
| ROOTS-TOMS-748-SOLVER | `toms748::toms748` | - |
| ROOTS-CHANDRUPATLA-SOLVER | `chandrupatla::chandrupatla` | - |
| ROOTS-ITP-SOLVER | `itp::itp` | - |
| ROOTS-RIDDERS-SOLVER | `ridders::ridders` | - |
| ROOTS-NEWTON-AND-HALLEY-WITH-BRACKET-SAFEGUARD | `newton::newton`, `newton::halley` | - |
| ROOTS-BRACKET-EXPANSION | `bracket::expand_bracket` | - |
| ROOTS-VALIDATION-REPORT-AND-RELEASE-DRY-RUN | Validation report, root re-exports, README table of solvers with measured evaluation counts, release 0.1 dry run (the owner publishes) | all seven rows above |
| ROOTS-C-LIBRARY-1 to -5 | C library `capi/`: C functions for every solver, header, C test, catalog replay through C, thread test, docs/c-api.md | ROOTS-VALIDATION-REPORT-AND-RELEASE-DRY-RUN |
| ROOTS-C-LIBRARY-6 and -7 | C library error details: `rm_roots_error`, the `_detail` functions, C smoke test, catalog replay, docs/c-api.md | ROOTS-C-LIBRARY-1 to -5 |
| ROOTS-WASM-1 to -5 | WebAssembly module `wasm/`, JavaScript wrapper `wasm/js/` with `.d.ts`, smoke test and types check, catalog replay under Node with equal bits, docs/wasm.md | ROOTS-C-LIBRARY-1 to -5 |

Each solver row edits only its own module file, its own test file and its own spec file(s), so the seven
rows run in parallel without conflicts.

## Not measured or not done in the seed

- The no_std build for `thumbv7em-none-eabihf` is a SKIPPED line in the gate: the target is not installed on
  the build hosts. `cargo test --no-default-features` runs the no_std mode on the host.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
