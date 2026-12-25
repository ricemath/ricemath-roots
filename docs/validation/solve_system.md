# solve_system

Roots of n equations with n unknowns (1 <= n <= 50): Powell dogleg with Broyden updates and a forward difference Jacobian.

```rust
pub fn solve_system<T: Float, F: FnMut(&[T], &mut [T]) -> bool>(f: F, x: &mut [T], options: &SystemOptions<T>, work: &mut [T]) -> Result<SystemRoot<T>, Error<T>>
```

## Where this comes from

- source: Powell's hybrid method: dogleg step with Broyden rank one updates (method text of the task ROOTS-SYSTEMS-OF-EQUATIONS-RS)
- locator: missing
- read: via
- via: the method text of the task ROOTS-SYSTEMS-OF-EQUATIONS-RS (this task is the way); no paper and no source code was read
- source: Householder QR with column pivoting (classical, no source text)
- locator: missing
- read: none

## How we know it is right

- O (high-precision oracle): oracle roots (mpmath Newton at 50 digits), tests/systems_data/systems.tsv made by tools/oracle/gen_systems.py; linear, Rosenbrock, boundary value problem with 10 unknowns, two equations — `tests/system.rs`.
- X (cross-implementation): no external solver was run: the analytic and the difference Jacobian runs must give the same root (tests/system.rs) — `tests/system.rs`.
- P (property of the result): the stop reason rule: Residual has max|F| <= f_tol, NoProgress for a system without a root, EvaluationLimit counts calls — `tests/system.rs`.

## Measured

Not in `docs/validation-report.json`: the system solvers are reached by the path `system::` and are not part of the fixture report. Measured accuracy is in `docs/expansion/systems-of-equations.md`.
