SVERIF definitions of done, written from the inputs only, 2026-12-07, base 87842bed

Input limits. Written from PLAN.md (scope, design points R1 to R14, rows, later list), the ten files of `spec/`
(the row text said nine: `spec/implicit.yaml` came with ROOTS-CORE-2 after the row text was written),
PROVENANCE.md, and the public signatures read with line filters: `src/lib.rs` (`pub mod`, `pub use`,
`pub const`), `pub fn`/`pub struct`/`pub enum`/`pub trait` lines of `src/batch.rs`, `src/float.rs`,
`src/options.rs`, `src/outcome.rs`, `src/implicit.rs`, `capi/include/ricemath_roots.h`, `wasm/src/lib.rs`
(`pub extern` lines), `wasm/js/roots.d.ts`, `go/*.go` and `go/cgo/*.go` (`func`/`type` lines),
`python/pyrmathroots/__init__.pyi` and `python/pyrmathroots/_native_pyo3.pyi`. No function body of `src/`
was read; `tests/`, `capi/tests/`, `python/*/tests/` and `tools/oracle/` were not read and no test was run.
Disclosure: one first Go grep over `go/*.go` was not limited to non-test files and printed the names (not the
bodies) of Go test functions; no statement below uses them. The upstream source was available on this
machine: SciPy 1.16.3 and mpmath 1.3.0 are installed; the public names of `scipy.optimize._zeros_py`
(`__all__`), `_chandrupatla.py`, `_bracket.py` and `scipy.optimize.elementwise` were listed by import, and the
signatures of `brentq`, `newton` and `_bracket_root` were printed. MINPACK was not read (PROVENANCE: later
rows only) and no paper was read (all citations are `read: via` or `none`). No download was tried. No value
below is a fixture value: numbers are the spec and PLAN.md rules (defaults, bounds, row counts).

Notation. "the 9 solvers" = `bisect`, `brent`, `toms748`, `chandrupatla`, `itp`, `ridders`, `newton`,
`halley`, `expand_bracket`. "the 6 bracketing solvers" = the first six. B = `2 + ceil(log2(abs(b - a) / xtol))`
(R12). Routes O, X, P as in R10 and R11. "Fresh point" = a problem or a bracket that is not a row of
`tests/fixtures/problems.tsv` or `problems_f32.tsv`, drawn by SVERIF-2 and solved with route O (mpmath, 60
digits) and route X (scipy 1.16.3 `brentq` and `toms748`).

## D1 Scope complete

| id | statement | input | check |
|---|---|---|---|
| D1.1 | Each of the 9 solvers exists as a public function in its PLAN.md module (`bisect`, `brent`, `toms748`, `chandrupatla`, `itp`, `ridders`, `newton` (newton and halley), `bracket` (expand_bracket)). | PLAN.md R7; spec `module` | `grep -n '^pub fn' src/<module>.rs` lists each name |
| D1.2 | Each of the 9 solvers has exactly the `signature` text of its spec (generic over `T: Float`, so one function serves f32 and f64). | spec `signature` of the 9 specs | compare the `pub fn` line (with its continuation) to the spec text |
| D1.3 | Each of the 9 solvers is re-exported at the crate root. | PLAN.md R7, row VALIDATION-REPORT | `grep -n 'pub use' src/lib.rs` names all 9 |
| D1.4 | `Float` is a sealed trait implemented for `f32` and `f64` only; a third type cannot implement it. | PLAN.md R1 | read `src/float.rs` trait lines; a compile-fail doc test or a scratch crate `impl Float for f16`-like type fails |
| D1.5 | `Float` offers `abs`, `copysign`, `sqrt`, `powf`, `log2`, `ceil`, `floor`, `min`, `max`, `next_up`, `next_down`, `midpoint`, `opposite_signs` and conversions. | PLAN.md R1 | `grep -n 'fn ' src/float.rs` lists each name |
| D1.6 | `Options { xtol, rtol, max_iter }` has public fields, is `#[non_exhaustive]`, and has `converged` and `validate`. | PLAN.md R3 | `grep -n 'non_exhaustive\|pub xtol\|pub rtol\|pub max_iter\|pub fn' src/options.rs` |
| D1.7 | `Root` has the fields `root, value, bracket: (lo, hi), iterations, evaluations, stop`; `Stop` has exactly `ExactZero`, `Tolerance`, `NoProgress`. | PLAN.md R4 | read the struct and enum lines of `src/outcome.rs` |
| D1.8 | `Bracket { lo, hi, f_lo, f_hi, evaluations }` exists and is returned by `expand_bracket`. | PLAN.md R5; spec expand_bracket `signature` | read the struct lines of `src/outcome.rs` |
| D1.9 | `Error` has exactly the four variants `NoSignChange { lo, hi, f_lo, f_hi }`, `NonFiniteValue { x, value }`, `InvalidInput { reason }`, `IterationLimit { best, bracket, iterations, evaluations }`, and implements `Display` and `core::error::Error`. | PLAN.md R6 | read the enum and `impl` lines of `src/outcome.rs` |
| D1.10 | Every spec has `status: implemented` and `tools/check_specs.py` passes. | spec `status`; AGENTS.md 3.3 | `grep -L 'status: implemented' spec/*.yaml` prints nothing; the gate runs the checker |
| D1.11 | No `todo!`, `unimplemented!`, `panic!("stub` or "not implemented" error text in `src/`, `capi/`, `wasm/src/`, `go/`, `python/`. | row text D1 | `grep -rn 'todo!\|unimplemented!\|not implemented\|stub' src capi/src wasm/src go python/pyrmathroots python/pyo3/src` finds no live stub |
| D1.12 | Upstream `scipy.optimize._zeros_py.__all__` = `newton, bisect, ridder, brentq, brenth, toms748, RootResults`: `bisect`, `ridder`, `brentq`, `toms748` and the bracketed form of `newton` (with `fprime` and `fprime2`) are in scope. | `__all__` of scipy 1.16.3 (listed by import); PLAN.md scope | read this list against D1.1 |
| D1.13 | Upstream names in neither the 0.1 scope nor the PLAN.md later list: `brenth`, `RootResults` (replaced by `Root`), the secant and unbracketed modes of `newton` (no `fprime`, `x1`, no bracket), `_chandrupatla_minimize`, `_bracket_minimum`, `elementwise.find_minimum`, `elementwise.bracket_minimum` (minimization), and the vector (elementwise) form of `find_root` and `bracket_root`. SVERIF-2 reports each as "not in scope and not listed as later" (a doc finding, not a code defect). | scipy names listed by import; PLAN.md "Later, not in 0.1" | read PLAN.md later list; each name is absent from it |
| D1.14 | Upstream `_chandrupatla` and `_bracket_root` map to `chandrupatla` and `expand_bracket` (scalar form). | PROVENANCE.md row 2; spec citations | read the spec citations |
| D1.15 | Items on the PLAN.md later list are absent from the core crate: no polynomial roots (Aberth-Ehrlich, companion), no systems (multidimensional Newton, Broyden, Powell hybrid), no complex roots. | PLAN.md "Later, not in 0.1" | `grep -rni 'aberth\|companion\|broyden\|hybrd\|complex' src` finds no public item |
| D1.16 | Public items beyond the PLAN.md scope are each covered by a spec or an owner row: `implicit::attach_derivative` (spec/implicit.yaml, row ROOTS-CORE-2), `batch::{bisect_batch, chandrupatla_batch, batch_kernel, BatchError}`, `BatchFloat`, `Scalar`, `VERSION`, feature `simd`. A public item with no spec and no row is named as a finding. | `src/lib.rs` `pub use`/`pub mod`; `src/batch.rs` `pub` lines | `ls spec/`; list rows of the task service by id for batch and simd |
| D1.17 | `attach_derivative` has the spec signature `pub fn attach_derivative<T: Float, const N: usize>(root: T, residual: num_core::Dual<T, N>, slope: T) -> Option<num_core::Dual<T, N>>`. | spec/implicit.yaml `signature` | compare with `src/implicit.rs` signature lines |
| D1.18 | The library dependencies are `libm` only, or each other dependency (for example `num_core`, named by spec/implicit.yaml) has an owner approval on record. | AGENTS.md 1.4 | `cargo tree --offline -e normal --depth 1` |
| D1.19 | The core crate keeps `forbid(unsafe_code)` in the default build; `unsafe` appears only under `src/simd/` (feature `simd`), `capi/` and `wasm/`, each block with `// SAFETY:`. | PLAN.md owner rules; AGENTS.md 3.4 | `grep -rn 'forbid(unsafe_code)' src/lib.rs`; `grep -rn 'unsafe' src capi/src wasm/src` and the SAFETY line before each |
| D1.20 | The crate builds and tests in `no_std` mode (`--no-default-features`) and the default feature is `std`. | PLAN.md owner rules; AGENTS.md 5.2 | `cargo test --offline --no-default-features` passes; `grep -n default Cargo.toml` |
| D1.21 | Licence `MIT OR Apache-2.0`, copyright holder as PLAN.md names, `publish = false`. | PLAN.md owner rules | `grep -n 'license\|publish' Cargo.toml`; LICENSE files present |

## D2 Formula correct (agreement with the oracle and upstream)

| id | statement | input | check |
|---|---|---|---|
| D2.1 | Each of the 6 bracketing solvers, f64, default options, on at least 50 fresh points per solver (new brackets of the scipy `_tstutils.py` families, new parameters of the aps families), meets route O: `abs(x - r) <= w + h + 2 ulp`. | spec `validation` route O | SVERIF-2 draws the points, solves them with mpmath at 60 digits, runs the solver, counts failures (0 expected) |
| D2.2 | Same as D2.1 for f32, with the bracket rounded to f32 and the function computed in f64 and rounded to f32. | PLAN.md R9; spec route O | as D2.1 with f32 |
| D2.3 | Each of the 6 bracketing solvers meets route X on the fresh points of D2.1: `abs(x - y) <= w + 2h + 8 eps abs(y) + 2 ulp` against scipy `brentq` and `toms748` at `xtol = 5e-324`, `rtol = 4 eps`. | spec route X; PLAN.md R10 | run scipy 1.16.3 on the same points |
| D2.4 | `newton` and `halley` meet routes O and X on fresh points of the families with derivatives (original f1 to f3 and aps), f32 and f64, with a fresh `x0` inside the bracket. | spec newton/halley `validation`; PLAN.md R13 | as D2.1 to D2.3 |
| D2.5 | `bisect` run on the bracket from `expand_bracket` meets route O and route X on fresh start intervals that hold no sign change. | spec expand_bracket `validation` | as D2.1, start interval drawn inside the true bracket |
| D2.6 | Route P on every fresh run of D2.1 to D2.5: `lo <= root <= hi`, `value == f(root)` bit for bit, and the stop reason meets its bracket rule. | PLAN.md R11; spec route P | property over the runs |
| D2.7 | `Options::converged(a, b, x)` is true exactly when `abs(b - a) <= xtol + rtol * abs(x)` (the rule of scipy `brentq`). | PLAN.md R3 | property test on random a, b, x, both types |
| D2.8 | `Options::default()` gives `xtol = 2e-12`, `rtol = 4 * EPSILON` of the type, `max_iter = 100`, equal to scipy `brentq` defaults (`xtol=2e-12`, `rtol=4*eps`, `maxiter=100`). | PLAN.md R3; scipy `brentq` signature | compare the struct values with `inspect.signature(scipy.optimize.brentq)` |
| D2.9 | `newton` takes the scipy Newton step `x - f/f'`; `halley` takes the scipy Halley step of `scipy.optimize.newton` with `fprime2`; on a fresh smooth problem with a start near a simple root, the accepted steps match the scipy iterates within 4 ulp until the safeguard acts. | spec newton/halley citations (behaviour reference) | run scipy `newton(f, x0, fprime, fprime2)` and log the crate iterates through the closure |
| D2.10 | `itp` uses `kappa1 = 0.2 / (b - a)`, `kappa2 = 2`, `n0 = 1`, and keeps the ITP worst case: at most B + 1 evaluations on every fresh run. | spec itp `summary`, `evaluations` | count evaluations with a counting closure |
| D2.11 | `expand_bracket` widens around the centre by `factor` per step (scipy `_bracket_root` behaviour); after k steps the width is the start width times `factor^k` within 2 ulp. | spec expand_bracket `summary`; scipy `_bracket_root` signature | record the points the closure sees |
| D2.12 | `attach_derivative` returns `dx/dp = -(df/dp) / (df/dx)`; on fresh points of the three spec families (closed forms 1/(2x), 1/p, 1/(3x^2)) it agrees with the closed form within 2 ulp. | spec/implicit.yaml `summary`, `validation` | property test against the closed forms at fresh x and p |
| D2.13 | Results are bit-identical across platforms (all transcendental math through `libm`). | AGENTS.md 5.2; PLAN.md R1 | `grep -rn 'f64::sqrt\|\.sqrt()\|\.powf(\|\.ln(' src` finds no std call outside the `Float` impl; compare bits of a fresh run on two targets if available |

## D3 Edges

| id | statement | input | check |
|---|---|---|---|
| D3.1 | Each of the 9 solvers returns `InvalidInput` for a NaN or infinite bracket end (and `x0` for newton and halley), before any evaluation. | PLAN.md R6 | counting closure: 0 evaluations; both types |
| D3.2 | Each of the 8 non-expansion solvers returns `InvalidInput` for `xtol` or `rtol` negative, NaN or infinite, and for `max_iter = 0`. | PLAN.md R3 `validate` | one call per bad option, both types |
| D3.3 | `xtol = rtol = 0` is accepted and every solver of the 8 ends with `Stop::NoProgress` and `hi == next_up(lo)` (or `ExactZero`). | PLAN.md R3, R4 | fresh points, both types |
| D3.4 | Each of the 8 non-expansion solvers accepts the bracket in either order with the same root bits. | PLAN.md R2 | swap a and b on fresh points |
| D3.5 | Each of the 8 non-expansion solvers returns `NoSignChange { lo, hi, f_lo, f_hi }` with the ordered ends and their values when `f(a)` and `f(b)` have the same sign. | PLAN.md R6 | `f(x) = x*x + 1` |
| D3.6 | A zero at a bracket end returns `Stop::ExactZero` with that end as root, for each of the 8; `expand_bracket` returns a bracket with that end. | PLAN.md R7 (`outcome::start` zero at an end); spec expand_bracket route P | `f(x) = x` on `[0, 1]` and `[-1, 0]` |
| D3.7 | A function value NaN or infinite inside the bracket gives `NonFiniteValue { x, value }` with the x that produced it, for each of the 9. | PLAN.md R6 | closure that returns NaN after k calls |
| D3.8 | `IterationLimit { best, bracket, iterations, evaluations }` is reachable from each of the 8 with `max_iter = 1` on a fresh problem; `best` lies in `bracket` and `evaluations` equals the closure count. | PLAN.md R6 | counting closure |
| D3.9 | `expand_bracket` returns `InvalidInput` for `factor <= 1`, NaN or infinite, and `NoSignChange` with the last interval when `max_steps` runs out. | PLAN.md R6 ("bad factor"); spec expand_bracket | calls with factor 1, 0.5, NaN, inf |
| D3.10 | `expand_bracket` stops with an error (no infinite end, no panic) when widening would overflow to infinity. | spec expand_bracket; row D3 | start `[MAX/2, MAX]`-type intervals with no sign change, both types |
| D3.11 | `newton` and `halley` refuse a step that leaves the bracket or does not shrink it and take a bisection step instead; with `f' = 0` at `x0` the run still converges. | PLAN.md scope ("A step is refused"); spec newton/halley `summary` | `f(x) = x^3 - x` type closure with flat start; check result and evaluation bound |
| D3.12 | `newton` and `halley` with `x0` outside `[a, b]` return `InvalidInput` (R2 says x0 inside the bracket), or the docs state the other rule. | PLAN.md R2 | call with x0 = b + 1 |
| D3.13 | Brackets of subnormal width (`[0, 4 * MIN_POSITIVE_SUBNORMAL]`-type) and brackets `[-MAX, MAX]` give a correct root without overflow, for each of the 8, both types. | row D3 | properties D2.6 on these brackets |
| D3.14 | Signed zeros: `[-0.0, 0.0]` and `f(x) = x` give `ExactZero` without error. | row D3 | direct call |
| D3.15 | f32 runs where f64 works but f32 loses: problems whose f32 end values round to a pole or overflow (the R9 dropped kinds) give `NonFiniteValue` or `NoSignChange`, never a wrong `Ok`. | PLAN.md R9 | fresh f32 brackets of the aps02 kind and fun4.5 kind |
| D3.16 | Every variant of `Error` is reachable from each public solver family (bracketing, derivative, expansion): a table of 4 variants x 9 solvers has no unreachable cell other than those the docs explain. | row D3 | one call per cell |
| D3.17 | `attach_derivative` returns `None` for slope 0 or non-finite, and keeps non-finite parts of the residual as the spec says. | spec/implicit.yaml `validation` | direct calls, both types |
| D3.18 | No solver panics on any input (also with `overflow-checks`): random brackets, options and closures. | row D3 | fuzz-style property run, 10^5 cases, under `catch_unwind` |

## D4 Properties

| id | statement | input | check |
|---|---|---|---|
| D4.1 | Evaluation bounds per run: bisect B; itp B + 1; ridders 2B; brent, toms748, chandrupatla 3B; newton, halley 2B + 1; expand_bracket 2 + 2 * steps. | PLAN.md R12; spec `evaluations` | counting closure on fresh runs |
| D4.2 | `Root::evaluations` equals the number of closure calls, exactly. | PLAN.md R2, R11 | counting closure |
| D4.3 | With defaults, bisect uses 9492 evaluations over the 204 f64 rows and 6156 over the 193 f32 rows; each faster solver uses fewer in total on the same rows. | PLAN.md R12; spec `evaluations` | replay totals from the test output or a fresh count |
| D4.4 | The bracket shrinks monotonically: each returned `(lo, hi)` is inside the start bracket and holds a sign change or an exact zero. | PLAN.md R4, R11 | property on fresh runs |
| D4.5 | Determinism: two runs with the same input give the same bits, iterations and evaluations. | AGENTS.md 5.2 | run twice and compare |
| D4.6 | Odd symmetry: for `g(x) = -f(-x)` on `[-b, -a]` each solver returns `-root` within the stop tolerance. | row D4 | fresh points |
| D4.7 | Sign symmetry: solving `-f` gives the same root bits as `f` for bisect, and a root within tolerance for the others. | row D4 | fresh points |
| D4.8 | Tighter tolerance never gives a worse error against route O: error(xtol/10) <= error(xtol) + 2 ulp. | PLAN.md R3 | sweep xtol on fresh points |
| D4.9 | `Stop::Tolerance` implies `Options::converged(lo, hi, root)`; `Stop::NoProgress` implies `hi == next_up(lo)`. | PLAN.md R3, R4 | property on fresh runs |
| D4.10 | `next_up(next_down(x)) == x` and `midpoint(a, b)` lies in `[min, max]` for all finite x, a, b, both types, including subnormals and `MAX`. | PLAN.md R1 | exhaustive f32 check, random f64 check |
| D4.11 | An f32 run of a function computed in f64 and rounded gives a root within the f32 route O bound of the f64 root. | PLAN.md R9 | compare paired runs |
| D4.12 | `bisect_batch` and `chandrupatla_batch` return per lane the same bits as `bisect` and `chandrupatla` on the same inputs (or the docs state the difference). | `src/batch.rs` `pub fn` lines | property over lanes, with and without feature `simd` |

## D5 Bindings agree

Error map of the base: Rust `NoSignChange`, `NonFiniteValue`, `InvalidInput`, `IterationLimit`; C status
`RM_ROOTS_OK 0`, `NO_SIGN_CHANGE 1`, `NON_FINITE_VALUE 2`, `INVALID_INPUT 3`, `ITERATION_LIMIT 4`,
`NULL_POINTER 5`, `PANIC 6`, `UNKNOWN_ERROR 7` (header lines 32-39); wasm `STATUS` adds `UNKNOWN_METHOD 100`.

| id | statement | input | check |
|---|---|---|---|
| D5.1 | C exposes, for f64 and `_f32`: `rm_roots_bisect`, `_brent`, `_toms748`, `_chandrupatla`, `_itp`, `_ridders`, `_newton`, `_halley`, `_expand_bracket`, each with a `_detail` form; plus `rm_roots_options_default(_f32)`, `rm_roots_status_name`, `rm_roots_version` (40 functions). | `capi/include/ricemath_roots.h` lines 87-184 | `grep -c '^int32_t rm_roots_\|^const char' capi/include/ricemath_roots.h`; each symbol is in `nm` of the built library |
| D5.2 | C maps each Rust error variant to its status 1-4; the `_detail` forms fill `rm_roots_error` (`x, value` for 2; `lo, hi, f_lo, f_hi` for 1 and 4; `reason` for 3, NUL-terminated within 64 bytes). | header lines 32-39, 73-80 | one C call per variant |
| D5.3 | C returns `NULL_POINTER` for a null callback or null out pointer and `PANIC` when the callback panics or unwinds, and never aborts. | header lines 37-38 | C smoke calls |
| D5.4 | C `rm_roots_result` holds `root, value, lo, hi, iterations, evaluations, stop`, with `stop` in `RM_ROOTS_STOP_*` 0-3; on error the partial result is defined as the header says. | header lines 40-43, 58-65 | compare with Rust `Root` on fresh points, bits equal |
| D5.5 | wasm exposes `f64` and `f32` `Solvers` with `defaults, bisect, brent, toms748, chandrupatla, itp, ridders, newton, halley, expandBracket`, plus `version` and `load`. | `wasm/js/roots.d.ts` lines 37-62 | Node script lists the keys |
| D5.6 | wasm throws `RootsError` with `status`, `code` and `partial` for each status 1-4 and `UNKNOWN_METHOD` for a bad method index of the raw export. | `roots.d.ts` lines 1-12, 55-61 | Node script, one call per status |
| D5.7 | The raw wasm exports `rm_roots_wasm_catalog_*` are test hooks; they are documented as such or absent from the release build. | `wasm/src/lib.rs` lines 44-56 | read docs/wasm.md; list exports of the release `.wasm` |
| D5.8 | Go pure exposes generic `Bisect, Brent, TOMS748, Chandrupatla, ITP, Ridders, Newton, Halley, ExpandBracket`, `DefaultOptions`, types `Float, Options, Stop, Root, Bracket`, using the standard library only. | `go/*.go` `func`/`type` lines | `go doc` list; `go.mod` has no `require` |
| D5.9 | Go pure maps the four variants to `NoSignChangeError`, `NonFiniteValueError`, `InvalidInputError`, `IterationLimitError` with the Rust fields, usable with `errors.As`. | `go/errors.go` lines 19-48 | Go call per variant |
| D5.10 | Go pure gives the same bits as Rust on fresh points for all 9 solvers and both types (it ports `libm` log2). | PROVENANCE.md (libm row) | paired runs, bit compare |
| D5.11 | Go cgo exposes `Bisect ... ExpandBracket` for float64 and `...F32` for float32 (18 functions) and maps C statuses 1-4 to the Go pure error types, `NULL_POINTER`/`PANIC`/`UNKNOWN_ERROR` to an error. | `go/cgo/rootscgo.go` lines 84-170 | Go call per status; bit compare with Go pure |
| D5.12 | Python ctypes (package `pyrmathroots`, stub `python/pyrmathroots/__init__.pyi`) exposes `bisect, brent, toms748, chandrupatla, itp, ridders, newton, halley, expand_bracket`, each with `_f32`, plus `default_options(_f32)`, `Options`, `Root`, `Bracket`, `Stop`. | `python/pyrmathroots/__init__.pyi` lines 12-106 | `python3 -c 'import pyrmathroots as r; print(r.__all__)'` |
| D5.13 | Python ctypes raises `NoSignChangeError`, `NonFiniteValueError`, `InvalidInputError`, `IterationLimitError` (all `RootsError`) for statuses 1-4 and `LibraryNotFoundError` when the C library is missing. | `__init__.pyi` lines 21-41 | one call per variant |
| D5.14 | pyo3 (package `pyrmathroots`, stub `python/pyrmathroots/_native_pyo3.pyi`) exposes the same 20 names as D5.12 plus `bisect_batch(_f32)`, `chandrupatla_batch(_f32)`, `batch_kernel`, `LengthMismatchError`, with the same four error classes. | `python/pyrmathroots/_native_pyo3.pyi` lines 9-154 | import and list names |
| D5.15 | An exception raised in a Python callback propagates to the caller (ctypes and pyo3) and is not turned into a wrong root. | row D5 | callback that raises |
| D5.16 | Each binding replays both fixture files within the route tolerances of `tests/common/replay.rs` (204 f64 rows, 193 f32 rows; newton and halley on the rows with derivatives) and its counts equal the Rust counts. | PLAN.md R11, rows C-LIBRARY, WASM | the binding replay tests pass; compare totals with D4.3 |
| D5.17 | Each binding's defaults equal Rust `Options::default()` for both types. | PLAN.md R3; header `rm_roots_options_default`; wasm `defaults` | one read per binding |
| D5.18 | The C library is thread safe: concurrent calls with separate contexts give the same results as serial calls. | PLAN.md row C-LIBRARY-1 to -5 (thread test) | threaded C run |

## D6 Docs

| id | statement | input | check |
|---|---|---|---|
| D6.1 | Each of the 9 solvers, `attach_derivative`, the batch functions, `Options`, `Root`, `Bracket`, `Stop`, `Error`, `Float` has a doc comment; `cargo doc` has no `missing_docs` warning. | AGENTS.md 5.1; row D6 | `RUSTDOCFLAGS='-D missing_docs' cargo doc --offline --no-deps` |
| D6.2 | The doc of each solver states the method, the citation of its spec with the same `read` level, and no locator the spec does not hold. | spec `citations`; AGENTS.md 4 | read each doc against its spec |
| D6.3 | The doc of each solver states the valid input range (finite ends, x0 inside, options rules), the error of each bad input and the evaluation bound of its spec. | PLAN.md R3, R6, R12 | read |
| D6.4 | The doc of each solver states the f32 rule (D45): general algorithms work in the caller's type `T`; no solver promotes to f64. | row D6 | `grep -n 'f32' src/<module>.rs` doc lines |
| D6.5 | Each public function has one example that compiles and runs. | row D6 | `cargo test --offline --doc` passes; count examples per item |
| D6.6 | The C header documents each function, status and struct; `docs/c-api.md`, `docs/wasm.md`, `docs/go.md` exist and name every public function of their surface. | rows C-LIBRARY, WASM; AGENTS.md 5.7 | grep each name in each document |
| D6.7 | README.md has the solver table with measured evaluation counts and those counts equal a fresh run. | PLAN.md row VALIDATION-REPORT | compare README numbers with a counting run |
| D6.8 | PLAN.md, README.md and the docs agree on what is in 0.1; a sentence that still calls C, wasm, Go or Python "later" is a doc finding only. | row D5 note | read |
| D6.9 | Citations: every spec citation with `read: via` names its `via`; no citation of a denylisted source (Numerical Recipes, TOMS 748 code, GSL, Boost) appears in the repository as a code source. | AGENTS.md 1.2, 4; PROVENANCE.md | `grep -rni 'numerical recipes\|gsl\|boost' src capi wasm go python docs` shows only the do-not-read notes |

## D7 Tests mean what they say

| id | statement | input | check |
|---|---|---|---|
| D7.1 | `tests/fixtures/` holds only files made by `tools/oracle/gen_fixtures.py`; `tools/check_fixtures.py` passes against `tests/fixtures/MANIFEST`. | AGENTS.md 2.1, 2.3 | gate step; `sha256sum` of each file against MANIFEST |
| D7.2 | Regenerating the fixtures with the pinned versions (mpmath 1.3.0, scipy 1.16.3) gives the same bytes apart from the date line. | AGENTS.md 2.5 | run the generator into a temporary folder and diff |
| D7.3 | No route O or X value comes from the crate: the generator imports no crate module and no binding. | AGENTS.md 2.4 | `grep -n 'import' tools/oracle/*.py` |
| D7.4 | The route tolerances are defined only in the fixture header and `tests/common/replay.rs`; no solver test widens them (no own `abs(x - r) <=` with a larger bound). | AGENTS.md 2.5; spec `validation` | `grep -n 'ulp\|tol' tests/<solver>.rs` |
| D7.5 | Each spec `validation` test file exists and runs routes O, X and P through `tests/common/replay.rs` for f32 and f64. | spec `validation`, `types` | `grep -n 'replay' tests/<module>.rs` per spec |
| D7.6 | `tests/replay_guard.rs` proves the helper rejects a wrong root, a wrong `value`, a bracket outside the rule and a wrong evaluation count. | PLAN.md R11 | read its test names; run it |
| D7.7 | The Rust catalog and the Python catalog hold the same 204 rows (family, parameters, bracket bits, x0) and `tests/catalog.rs` checks the derivatives by central differences. | PLAN.md R8, R13 | the catalog test passes |
| D7.8 | No `#[ignore]` without a reason string; no skipped Go, C, Node or Python test without a stated reason. | row D7 | `grep -rn '#\[ignore' tests capi wasm`; `grep -rn 't.Skip\|skipTest\|pytest.mark.skip' go python` |
| D7.9 | Mutation testing on `src/` meets the bar of the done record; each surviving mutant is listed with a reason. | row text (mutants at the bar) | `cargo mutants --offline` result file |
| D7.10 | `tools/gate.sh` ends with `GATE GREEN`; clippy with warnings as errors and `rustfmt --check` pass. | AGENTS.md 5.1, 5.4 | run the gate |
| D7.11 | Each new test of the crate runs under 1 minute. | owner standing rule 4 | `cargo test -- --report-time` style timing or wall time per binary |

## Scope added since 2026-12-09

Written on 2026-12-26 before any body of `src/polynomial.rs`, `src/sturm.rs` or `src/system.rs` was read. Sources: PLAN.md,
`spec/polynomial/polynomial.yaml`, `spec/sturm/sturm.yaml`, `spec/solve_system.yaml`, `spec/solve_system_with_jacobian.yaml`,
PROVENANCE.md and the public signatures. The 25 new public names are listed by
`git grep -hoE '^ *pub (const )?fn [a-z0-9_]+' <old commit> -- src` against the same command on the head: `Complex::new`,
`cubic_roots`, `quadratic_roots`, `polynomial_roots`, `polynomial_roots_work_len`, `polynomial_root_errors`,
`square_free_part`, `has_multiple_root`, `sturm_sequence`, `count_real_roots`, `count_real_roots_rational`,
`count_real_roots_in`, `count_real_roots_in_rational`, `count_positive_roots`, `count_negative_roots`, `sign_changes`,
`root_bound`, `isolate_real_roots`, `refine_real_roots`, `real_roots`, `work_len` (module `system`), `SystemRoot::x`,
`SystemRoot::f`, `solve_system`, `solve_system_with_jacobian`. Coefficients: constant term first (the module pages and the spec
`range` line). `eps` is the machine epsilon of the type. A "fresh point" is a row of `tests/sverif/generated/fresh_points.tsv` of
kind `quad`, `cubic`, `poly`, `sturm_all`, `sturm_in` or `sys`, made by `tools/sverif/fresh_points.py` with mpmath at 50 digits
(or exact Python integers and fractions), not a row of `tests/fixtures/`.

### D1 Scope complete (added)

| id | statement | input | check |
|---|---|---|---|
| D1.22 | `quadratic_roots` (degree 2) and `cubic_roots` (degree 3) return all roots of a real polynomial as `SmallRoots` with `re` and `im` arrays, for `f32` and `f64`. | spec polynomial `signatures`, `types` | call both for each type on a fresh point |
| D1.23 | `polynomial_roots` returns all `n` roots of a real polynomial of degree `n >= 1` in `roots`, the number of sweeps as `Ok`, using `work` of length `polynomial_roots_work_len(n)`. | spec polynomial `signature` | fresh points of kind `poly`, degrees 4 to 8 |
| D1.24 | `polynomial_root_errors` gives for each root a distance bound; `polynomial_roots_work_len` gives the work length and `Complex::new` builds a root. | spec polynomial `summary` | read the result on a fresh point |
| D1.25 | `count_real_roots`, `count_real_roots_rational`, `count_real_roots_in`, `count_real_roots_in_rational`, `count_positive_roots` and `count_negative_roots` count the distinct real roots (without multiplicity) of an integer polynomial, in total, in `(a, b]`, and on each side of 0. | spec sturm `formula` | fresh points of kind `sturm_all` and `sturm_in` |
| D1.26 | `square_free_part`, `has_multiple_root`, `sturm_sequence`, `sign_changes` and `root_bound` give the square-free part, the repeated-root flag, the Sturm sequence, the sign changes of a list, and a bound on the size of the roots. | spec sturm `functions` | fresh points; hand cases |
| D1.27 | `isolate_real_roots`, `refine_real_roots` and `real_roots` give one interval for each distinct real root, a refined root with its width, and both steps in one call. | spec sturm `functions` | fresh points of kind `sturm_all` |
| D1.28 | `solve_system` (difference Jacobian) and `solve_system_with_jacobian` (Jacobian of the caller) solve `n` equations in `n` unknowns, `1 <= n <= 50`; `work_len(n)` gives the work length; `SystemRoot::x` and `SystemRoot::f` give the root and the residual vector, each of `n` values. | spec solve_system `summary`, `signature` | fresh points of kind `sys` |

### D2 Formula (added)

| id | statement | input | check |
|---|---|---|---|
| D2.14 | `quadratic_roots` and `cubic_roots` equal the roots of the polynomial: each root is within `64 eps` times the condition bound `sum |c_i| |z|^i / |p'(z)|` of the mpmath root, for all fresh points of both types. | spec polynomial route O | compare with the `quad` and `cubic` rows |
| D2.15 | `polynomial_roots` equals the roots of mpmath `polyroots` at 50 digits within the condition bound of the spec, as a set (pairing by nearest root). | spec polynomial route O | `poly` rows |
| D2.16 | `polynomial_root_errors` gives for each root a bound that is at least the true distance to the nearest true root, when the root is simple. | spec polynomial route P | `poly` rows, errors against the oracle roots |
| D2.17 | `polynomial_roots_work_len(n)` is `3 * (n + 1)` and `work_len(n)` of `system` is `2 n^2 + 11 n`. | the public docs of both functions | compare with the formulas for n = 1 to 50 |
| D2.18 | Each Sturm count equals the exact count: `V(a) - V(b)` of the formula in the spec, equal to the number of distinct real roots in `(a, b]`; the `_rational` forms equal the count of the integer polynomial with cleared denominators. | spec sturm `formula` | `sturm_all` and `sturm_in` rows from exact construction |
| D2.19 | `square_free_part(p)` is `p / gcd(p, p')` up to a positive scale and has the same distinct real roots; `has_multiple_root` is true exactly when some root has multiplicity 2 or more. | spec sturm `summary` | rows with a repeated factor |
| D2.20 | `real_roots` and `refine_real_roots` give each real root within 4 ulp of the mpmath root for a well separated root; each interval of `isolate_real_roots` holds exactly one root. | spec sturm route X | `sturm_all` rows with 30-digit roots |
| D2.21 | `solve_system` and `solve_system_with_jacobian` end on a root: `max|F_i| <= f_tol` for stop `Residual`, and the root equals the mpmath `findroot` root at 50 digits within `1e-6 max(1, |x|)` on the fresh systems. | spec solve_system route O | `sys` rows |
| D2.22 | `sign_changes` counts the sign changes of a list of integers, zeros dropped; `root_bound(c)` is at least the largest absolute value of a real root. | module page (Descartes rule, Cauchy bound) | `sturm_all` rows |

### D3 Edges (added)

| id | statement | input | check |
|---|---|---|---|
| D3.19 | `quadratic_roots` and `cubic_roots` return `InvalidInput` for a zero leading coefficient and for any NaN or infinite coefficient; no other error. | the public error text | each bad input |
| D3.20 | `quadratic_roots` and `cubic_roots` keep the roots right near a regime change: a discriminant of 0 or within a few eps of 0 (double root, pair of conjugate roots), `b` much larger than `a` and `c` (cancellation), and the largest finite coefficients. | spec polynomial citation (no cancellation form) | rows near `b^2 = 4ac`; a very large `b` |
| D3.21 | `polynomial_roots` returns `InvalidInput` for a length of `roots` other than `n`, a short `work`, a NaN, infinite or zero leading coefficient, a list of fewer than 2 values, `max_iter = 0`; zeros of the low end of the list give exact zero roots that come last. | the public docs | each bad input; a list with trailing zero roots |
| D3.22 | `polynomial_root_errors` returns `InvalidInput` for a wrong length; the bound is 0 when `p(z)` is exactly 0, and infinite when `p'(z) = 0` and `p(z)` is not. | the public docs | each case |
| D3.23 | The Sturm functions return `InvalidInput` for an empty or zero polynomial, a degree above 30, `a >= b`, a zero denominator and a short output slice, and `Overflow` when an `i128` value does not fit; a count is exact or an error, never another number. | spec sturm `range` | each bad input; coefficients near `i64::MAX` with degree 30 |
| D3.24 | `count_real_roots_in` counts a root at the right end `b` and not a root at the left end `a`; a root at 0 is in neither `count_positive_roots` nor `count_negative_roots`; a polynomial of degree 0 has 0 roots. | spec sturm `formula` (half-open interval) | rows with a root at a bound; `[5]`; `[0, 1]` |
| D3.25 | `root_bound`, `isolate_real_roots` and `refine_real_roots` with the coefficients `i64::MIN`, `i64::MAX`, a tiny root of about 1e-9 and a large root of about 1e9 give a result or an error, no panic and no wrong count. | spec sturm `range` | boundary coefficients |
| D3.26 | `solve_system` and `solve_system_with_jacobian` return `InvalidInput` for `n = 0`, `n > 50`, a short `work`, a non-finite start and a bad option (negative or NaN `f_tol` or `x_tol`, `max_evals = 0`, a wrong `scale` or `step`); `NonFiniteValue` for a NaN residual at the start. | the public docs | each bad input |
| D3.27 | A system with no root ends with a stop reason (`NoProgress` or `EvaluationLimit`) and not `Residual`; `EvaluationLimit` counts calls of `f`: `evaluations <= max_evals`. | spec solve_system route P | `x^2 + 1 = 0` as a system; `max_evals = 3` |

### D4 Properties and identities (added)

| id | statement | input | check |
|---|---|---|---|
| D4.13 | The complex roots of `quadratic_roots`, `cubic_roots` and `polynomial_roots` of a real polynomial come as exact conjugate pairs (equal `re`, `im` of opposite sign, same bits); the same input gives the same bits on a second run. | spec polynomial route P | `quad`, `cubic` and `poly` rows |
| D4.14 | The product of `(x - z_k)` over the roots of `polynomial_roots` gives back the coefficients within the condition bound; scaling all coefficients by 2 does not change the roots. | spec polynomial route X | rows; scaled copy |
| D4.15 | `count_real_roots(p)` equals `count_positive_roots(p) + count_negative_roots(p) + (1 if p(0) = 0 else 0)` and equals `count_real_roots_in(p, -B, B)` with `B` an integer above `root_bound(p)`; `count_real_roots(p)` equals `count_real_roots(q)` when `q` is `p` times a positive integer. | spec sturm `formula` | `sturm_all` rows |
| D4.16 | The count of the positive roots is at most `sign_changes(c)` and differs from it by an even number (rule of Descartes) when all roots are real or when `p` has no multiple root. | module page | `sturm_all` rows |
| D4.17 | For `a < m < b`: `count_real_roots_in(p, a, b) = count_real_roots_in(p, a, m) + count_real_roots_in(p, m, b)`; the rational form with denominators 1 gives the same counts. | spec sturm `formula` | `sturm_in` rows |
| D4.18 | `real_roots` is in increasing order, each `RefinedRoot` has `width >= 0` and its interval holds the root; `isolate_real_roots` gives disjoint intervals; the number equals `count_real_roots`. | spec sturm `summary` | `sturm_all` rows |
| D4.19 | `solve_system` and `solve_system_with_jacobian` give the same root within `1e-6 max(1, |x|)` on a smooth system; `SystemRoot::f()` equals `F(x())` at the result; the same input gives the same bits. | spec solve_system route X | `sys` rows |

### D5 Bindings (added)

| id | statement | input | check |
|---|---|---|---|
| D5.19 | The surface that the C header, the wasm module, the Go package and the Python stubs give for the polynomial and the Sturm functions names functions of the crate and no other function; a function of the crate that a binding does not give is not a finding unless a doc says it is. | PLAN.md row C-LIBRARY, docs/c-api.md | grep the names of the new functions in each binding file; report each name missing |
| D5.20 | `docs/c-api.md`, `docs/go.md` and `docs/python.md` name each of the functions of the surface of D5.19 that they give. | AGENTS.md 5.7 | grep |

### D6 Docs (added)

| id | statement | input | check |
|---|---|---|---|
| D6.10 | Each of the 25 new public functions has a doc comment with usage, an example that compiles and runs, and the error cases; `cargo doc` has no `missing_docs` warning. | AGENTS.md 5.1 | `RUSTDOCFLAGS='-D missing_docs' cargo doc --offline --no-deps`; `cargo test --offline --doc` |
| D6.11 | Each doc and spec states the order of the coefficients (constant term first) and the limits (degree 30 for the Sturm functions, `n` at most 50 for the systems). | spec `range` | read |
| D6.12 | The citations of the three new specs use `read: via` or `read: none` with `locator: missing`; no locator is written that the spec did not read; no denylisted source. | AGENTS.md 4 | read the spec files; grep |

### D7 Tests (added)

| id | statement | input | check |
|---|---|---|---|
| D7.12 | `tests/polynomial.rs`, `tests/sturm.rs` and `tests/system.rs` exist, use the data of `tests/fixtures_polynomial/`, `tests/fixtures_sturm/`, `tests/systems_data/` made by `tools/oracle/gen_polynomial.py`, `gen_sturm.py`, `gen_systems.py`, and the generators import no module of the crate. | spec `validation` | `ls`; `grep -n import tools/oracle/gen_*.py` |
| D7.13 | The fresh points of the new families come from `tools/sverif/fresh_points.py`, not from the fixtures of D7.12: no input of a fresh row is an input of those fixtures. | task text | compare the keys of the rows in a script |
