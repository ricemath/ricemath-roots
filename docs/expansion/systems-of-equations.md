# Systems of equations (Rust)

Module `ricemath_roots::system`. Later tasks for other languages read the signatures below.

## Signatures

```rust
pub const MAX_UNKNOWNS: usize = 50;
pub const fn work_len(n: usize) -> usize; // 2 n^2 + 11 n

pub fn solve_system<T: Float, F: FnMut(&[T], &mut [T]) -> bool>(
    f: F, x: &mut [T], options: &SystemOptions<'_, T>, work: &mut [T],
) -> Result<SystemRoot<T>, Error<T>>;

pub fn solve_system_with_jacobian<T: Float,
    F: FnMut(&[T], &mut [T]) -> bool, G: FnMut(&[T], &mut [T]) -> bool>(
    f: F, jac: G, x: &mut [T], options: &SystemOptions<'_, T>, work: &mut [T],
) -> Result<SystemRoot<T>, Error<T>>;
```

- `f(x, out)` fills the residual slice; `false` means the point is not allowed. `jac(x, out)` fills
  the row-major `n * n` Jacobian (`out[i * n + j] = dF_i/dx_j`).
- `SystemOptions { f_tol, x_tol, max_evals, scale, step }` (defaults: `f_tol = max(1e-10, 32 eps)`,
  `x_tol = 8 eps`, `max_evals = 10000`, scale `|x_j|` or 1, difference step
  `sqrt(eps) max(|x_j|, scale_j)`).
- `SystemRoot { stop, residual, iterations, evaluations, jacobian_evaluations, condition }` with
  methods `x()` and `f()` (fixed arrays of 50, no allocation). `SystemStop` is `Residual`, `Step`,
  `NoProgress` or `EvaluationLimit`.
- Errors are the crate's `Error`: `InvalidInput` for `n` outside 1 to 50, a short `work`, a
  non-finite or refused start point, a bad option, a refused difference step or Jacobian;
  `NonFiniteValue` for a NaN or infinite residual at the start or in a difference step.
- `f32` and `f64` work through `Float`; the module has no separate `_f32` names.

## Measured accuracy

Reference roots: `tools/oracle/gen_systems.py` (mpmath, 50 digits; shares no code with the crate),
data file `tests/systems_data/systems.tsv`. `tests/system.rs` checks: a linear system of 4 unknowns
in one Newton step with the exact Jacobian (error below 1e-13); the Rosenbrock system, the boundary
value problem with 10 unknowns and the two-equation example (error below 1e-9 with both Jacobians);
the Powell singular function (slow, linear convergence: more than 15 steps, error below 1e-2 at
`f_tol = 1e-8`); a system without a root (`NoProgress`); a refused point; the call limit; 50
unknowns; `f32`.

## Languages that have the functions now

Go (`SolveSystem`, `SolveSystemWithJacobian`, `go/system.go`, a port of the Rust code), Ada (`Solve_System`, `Solve_System_With_Jacobian` in `Generic_Systems`, a port), JavaScript and TypeScript (`solveSystem`, `solveSystemWithJacobian`, `wasm/js`), C (`capi/include/ricemath_roots.h`), Python (ctypes), C# (`Roots.SolveSystem`), Fortran, Java (`Roots.solveSystem`), Perl (`solve_system`) and R (`roots_solve_system`). Not yet: the compiled Python module (pyo3), MATLAB and Octave, and COBOL. Not possible: the Excel add-in (`excel/`), because a cell cannot hold a callback; `docs/excel.md` says so (the repository has no `excel-xll/` folder). The C exports take caller buffers: `x` (start and root), `fx`, `work` of `rm_roots_system_work_len(n)` numbers, and a callback that returns 0 to refuse a point.

## Left out, with the reason

- Uncertainty versions (`_u`, `_propagate`): the crate has none, and for a system the first-order
  rule needs `dF/dp` for each parameter and the inverse of the Jacobian; the caller can use the
  returned `condition` and its own Jacobian. No useful rule fits the signature without allocation.
- Separate `_f32` names: the functions are generic over `Float`.
- Crate-root re-exports and C, WebAssembly and language bindings: the next tasks do that.
- Route X (an external solver such as scipy `fsolve`) is not run: the analytic and the difference
  Jacobian runs are compared instead.
- The Jacobian scaling of the trust region is fixed at the start (the scales do not follow `x`).
