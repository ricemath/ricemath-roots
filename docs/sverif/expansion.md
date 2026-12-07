SVERIF expansion plan: convenience, sibling and adjacent functions after release 0.1, 2026-12-07

Input limits. Written from PLAN.md (scope of release 0.1, the list "Later, not in 0.1", design points R1 to
R14), the ten files of `spec/`, PROVENANCE.md, AGENTS.md, docs/sverif/dod.md and the `pub use` lines of
`src/lib.rs` (plus the `pub fn` lines of `src/batch.rs`). Upstream: SciPy 1.16.3 and mpmath 1.3.0 are
installed on the run machine; only public names, signatures and the first docstring line were read by import:
`scipy.optimize._zeros_py.__all__` (`newton`, `bisect`, `ridder`, `brentq`, `brenth`, `toms748`),
`scipy.optimize.elementwise` (`bracket_root`, `find_root`, `bracket_minimum`, `find_minimum`), the
signatures of `newton`, `root_scalar` and `elementwise.bracket_root`, and the first lines of the docstrings of
`root_scalar`, `fsolve`, `root`, `minimize_scalar`, `golden`, `brent`, `mpmath.findroot` and
`mpmath.polyroots`. No function body was read. No paper was read.
SKIPPED: MINPACK source (not on the machine; no download tried; the names `hybrd` and Powell hybrid come from
PLAN.md and the PROVENANCE row only). SKIPPED: catalog shelf rows other than NUM-3 (the plan repository is not
in this repository; where another crate should own a candidate, the owning row is "owner to name").
No reference value is written here; the oracle routes name generators, not numbers.

Notation. Kinds: C = convenience, S = sibling, A = adjacent. Routes O, X, P as in PLAN.md R10, R11 and the
spec files. Size is in rows of size m: "core" is the Rust function with spec, oracle problems and fixtures;
"+b" is the work of each done-bar binding (C `capi/`, wasm `wasm/`, Go pure `go/`, Go cgo `go/cgo/`, Python
ctypes `python/ricemath_roots/`, pyo3 `python/pyo3/`), about one row of size m for all six bindings of one
function of the same shape as an existing one, two rows when the shape is new (slices, callbacks with a new
arity, complex numbers). Licences: SciPy 1.16.3 BSD-3-Clause, mpmath 1.3.0 BSD-3-Clause, MINPACK BSD-like.

## Candidates

| # | kind | name and Rust signature sketch | why a user wants it (source) | source and licence | oracle | size | needs |
|---|---|---|---|---|---|---|---|
| 1 | C | `solve_level`: `fn solve_level<T: Float, F: FnMut(T) -> T>(f: F, level: T, a: T, b: T, options: &Options<T>) -> Result<Root<T>, Error<T>>` (Brent on `f(x) - level`) | Inverse form: users hold a target value y and want x with f(x) = y (an inverse function, an inverse CDF); frequent use | classical (no source text); Brent as in `spec/brent.yaml` | O (mpmath bisection of f - y), X (scipy `brentq` on f - y), P | core 1, +b 1 | generator: problems with a level column (tools/oracle change, own row); `Root::value` meaning (f or f - y) |
| 2 | C | `solve_near`: `fn solve_near<T: Float, F: FnMut(T) -> T>(f: F, x0: T, step: T, options: &Options<T>) -> Result<Root<T>, Error<T>>` (`expand_bracket` then `brent`) | Users have a guess, not a bracket; upstream `root_scalar` and `elementwise.bracket_root` + `find_root` take a start point | scipy 1.16.3 `root_scalar`, `elementwise.bracket_root` signatures (BSD-3-Clause) | O, X (scipy `bracket_root` + `brentq`), P | core 1, +b 1 | error type: which error when expansion fails (`NoSignChange` of the last interval) |
| 3 | C | `expand_bracket_bounded`: `fn expand_bracket_bounded<T: Float, F: FnMut(T) -> T>(f: F, a: T, b: T, lo_limit: T, hi_limit: T, factor: T, max_steps: u32) -> Result<Bracket<T>, Error<T>>` | Domain limits (x > 0 for a log, a probability in [0, 1]); upstream `bracket_root` has `xmin`, `xmax` | scipy 1.16.3 `elementwise.bracket_root` signature (BSD-3-Clause), behaviour of `_bracket.py` | O, X (scipy `bracket_root` with xmin/xmax), P | core 1, +b 1 | decision: growth toward a limit (scipy shrinks the gap to the limit; docstring body to read) |
| 4 | C | `brent_batch`: `fn brent_batch<T: BatchFloat, F: FnMut(usize, &[T], &mut [T])>(f: F, a: &[T], b: &[T], options: &Options<T>, out: &mut [Result<Root<T>, Error<T>>]) -> Result<(), BatchError>` | Batch form: many brackets with one vectorised call, as `bisect_batch` and `chandrupatla_batch` today; upstream `elementwise.find_root` is elementwise | scipy 1.16.3 `elementwise.find_root` (BSD-3-Clause); `src/batch.rs` form | O, X, P per lane through `tests/common/replay.rs` | core 2, +b 2 (slice callbacks) | `src/batch.rs` is shared: a row of its own may edit it; lane divergence of Brent steps (per-lane state) |
| 5 | C | `toms748_batch`: same shape as #4 | Batch form of the fastest solver on the catalog (PLAN.md R12 counts) | as #4; Alefeld-Potra-Shi 1995 (paper) | O, X, P per lane | core 2, +b 1 after #4 | #4 first (shared lane machinery) |
| 6 | C | `Options::with_tolerances(xtol, rtol, max_iter)` and `f32`/`f64` default presets | `Options` is `#[non_exhaustive]`: a crate user cannot write a struct literal; frequent use | none (API form only) | P only (no root) | core 1 (small), +b 0 (bindings take numbers) | `src/options.rs` is shared: owner row; no oracle needed |
| 7 | S | `secant`: `fn secant<T: Float, F: FnMut(T) -> T>(f: F, a: T, b: T, x0: T, x1: T, options: &Options<T>) -> Result<Root<T>, Error<T>>` (secant with bracket safeguard) | scipy `newton` without `fprime` and with `x1` runs the secant method; users without a derivative | scipy 1.16.3 `newton` signature in `_zeros_py.py` (BSD-3-Clause); classical method | O, X, P (same rule as Newton) | core 1, +b 1 | x1 inside the bracket rule; evaluation bound (2B + 2 proposed) |
| 8 | S | `brenth`: `fn brenth<T: Float, F: FnMut(T) -> T>(f: F, a: T, b: T, options: &Options<T>) -> Result<Root<T>, Error<T>>` | In `__all__` of `_zeros_py.py`, not in PLAN.md 0.1; parity with scipy users who call `brenth` | scipy 1.16.3 `brenth` docstring (BSD-3-Clause); its reference to be read | O, X (scipy `brenth` added to route X), P | core 1, +b 1 | generator change for route X (own row); low gain over `brent` |
| 9 | S | `aberth`: `fn aberth<T: Float, const N: usize>(coeffs: &[T; N + 1], roots: &mut [Complex<T>; N], options: &Options<T>) -> Result<PolyRoots, Error<T>>` | PLAN.md later list: polynomial roots (Aberth-Ehrlich); reason not in 0.1: needs complex values and a buffer (no allocation). Still holds: no `Complex` type in the crate | Aberth 1973, Ehrlich 1967 (papers, not read); mpmath 1.3.0 `polyroots` docs (BSD-3-Clause) as oracle | O (mpmath `polyroots` at 60 digits), P (residual and root count); no X route named yet | core 3, +b 2 (complex arrays) | a `Complex<T>` type (or another crate), const-generic arity form (stable Rust has no `N + 1`), a polynomial problem set |
| 10 | S | `companion_roots`: `fn companion_roots<T: Float>(coeffs: &[T], work: &mut [T], roots: &mut [Complex<T>]) -> Result<usize, Error<T>>` | PLAN.md later list: companion matrix; reason not in 0.1: needs an eigenvalue solver. Still holds | classical; the eigen solver must come from an allowed source | O (mpmath `polyroots`), P | core 4 or more | another crate: dense eigenvalues (linear algebra row, owner to name) |
| 11 | S | `newton_system`: `fn newton_system<T: Float, const N: usize, F: FnMut(&[T; N], &mut [T; N], &mut [[T; N]; N])>(f: F, x0: [T; N], options: &Options<T>) -> Result<SystemRoot<T, N>, Error<T>>` | PLAN.md later list: multidimensional Newton; reason: needs a linear solve and new result types. Still holds | classical; MINPACK (BSD-like) for behaviour | O (mpmath `findroot`, multidimensional), P (residual norm) | core 3, +b 2 | small dense LU (here or a linear algebra crate), vector `Options` (norm choice), a system problem set |
| 12 | S | `broyden`: same shape as #11 without the Jacobian argument | PLAN.md later list: Broyden; reason as #11, still holds | classical (Broyden 1965, paper not read) | O (mpmath `findroot`), P | core 2 after #11 | #11 first |
| 13 | S | `hybrid_powell`: as #11, MINPACK `hybrd`/`hybrj` form | PLAN.md later list: Powell hybrid from MINPACK; scipy `fsolve` wraps it ("Find the roots of a function") | MINPACK (BSD-like; source allowed, not read: SKIPPED above) | O (mpmath `findroot`), X (scipy `fsolve`), P | core 4 to 5, +b 2 | read MINPACK source (licence row exists), QR updates, dogleg; a research row first |
| 14 | A | `find_minimum`: `fn find_minimum<T: Float, F: FnMut(T) -> T>(f: F, a: T, m: T, b: T, options: &Options<T>) -> Result<Minimum<T>, Error<T>>` | Next topic of users of this crate; scipy `elementwise.find_minimum`, `minimize_scalar`, `golden`, `brent` | scipy 1.16.3 (BSD-3-Clause), docstrings only; owner: an optimisation crate of the catalog, not NUM-3 (row id owner to name) | O (mpmath minimum by bisection of f'), X (scipy `find_minimum`), P (bracket rule) | core 2, +b 1 | owning crate decision; a minimum problem set |
| 15 | A | `bracket_minimum`: `fn bracket_minimum<T: Float, F: FnMut(T) -> T>(f: F, x0: T, step: T, factor: T, max_steps: u32) -> Result<MinBracket<T>, Error<T>>` | Partner of #14 as `expand_bracket` is of the solvers; scipy `elementwise.bracket_minimum` | scipy 1.16.3 (BSD-3-Clause), signature and docstring; owner as #14 | O, X (scipy `bracket_minimum`), P | core 1, +b 1 | #14 owner decision |
| 16 | A | `fixed_point`: `fn fixed_point<T: Float, F: FnMut(T) -> T>(g: F, x0: T, options: &Options<T>) -> Result<Root<T>, Error<T>>` (Steffensen acceleration) | Users with x = g(x) forms; scipy `optimize.fixed_point` | scipy `_minpack_py.py` is not in PROVENANCE.md: add a row first (BSD-3-Clause); this crate (NUM-3) can own it | O (mpmath bisection of g(x) - x on a bracket), P | core 1, +b 1 | PROVENANCE row; no bracket in the API, so a safeguard decision |

Count: 16 candidates (6 C, 7 S, 3 A).

## Sibling notes (PLAN.md reasons, checked today)

- Polynomial roots, systems, complex roots: the reason (no complex type, no linear algebra, no allocation in a
  `no_std` crate with `libm` as only dependency, AGENTS.md 1.4) still holds. Each needs an owner decision on
  a type or a dependency before code.
- `secant` and `brenth` were never named in PLAN.md; they are in `_zeros_py.py` of the pinned SciPy. No reason
  blocks them.
- Python package and other languages: now done by the bindings rows; not a candidate.

## Draft specs

`docs/sverif/proposed/` holds drafts in the form of `spec/` with `status: proposed` for the five best
candidates: `solve_level.yaml`, `solve_near.yaml`, `expand_bracket_bounded.yaml`, `secant.yaml`,
`brent_batch.yaml`. They are not in `spec/`, so `tools/check_specs.py` does not read them; a later row moves a
draft to `spec/` with its function.

## Ranked list (best ratio of use to size first)

1. `solve_level` (#1): decide whether `Root::value` holds f(x) or f(x) - level, and the generator change.
2. `solve_near` (#2): decide the default growth factor and which error a failed expansion returns.
3. `secant` (#7): decide whether x1 must lie in the bracket and the evaluation bound.
4. `expand_bracket_bounded` (#3): read the `_bracket.py` docstring body for the limit rule; decide f32 limits.
5. `brent_batch` (#4): owner approves a row that edits the shared `src/batch.rs`.
6. `Options::with_tolerances` (#6): owner row for the shared `src/options.rs`; name of the constructor.
7. `toms748_batch` (#5): after #4; decide one shared lane engine or one per method.
8. `fixed_point` (#16): add the PROVENANCE row for `_minpack_py.py`; decide the safeguard.
9. `brenth` (#8): decide whether parity with scipy is worth a route X change.
10. `find_minimum` (#14): owner names the catalog crate that owns minimisation.
11. `bracket_minimum` (#15): with #14.
12. `aberth` (#9): decide the complex type (own or from a crate) and the buffer API.
13. `newton_system` (#11): decide the linear solve home (here or a linear algebra crate).
14. `broyden` (#12): after #11.
15. `hybrid_powell` (#13): research row: read MINPACK `hybrd` first.
16. `companion_roots` (#10): needs an eigenvalue crate; decide its owner.
