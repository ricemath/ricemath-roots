# implicit

The derivative of a root solved with plain numbers, from the solved equation `f(x, p) = 0`: `dx/dp = -(df/dp) / (df/dx)` at the root. It is not a solver and makes no function evaluations.

```rust
pub fn attach_derivative<T: Float, const N: usize>(root: T, residual: num_core::Dual<T, N>, slope: T) -> Option<num_core::Dual<T, N>>
```

## Where this comes from

- source: Implicit function rule (classical, no source text)
- locator: missing
- read: none

## How we know it is right

- `tests/implicit.rs`: independent formulas 1/(2x), 1/p, 1/(3x^2) at the solved root in f32 and f64; invalid inputs; nonfinite parts kept.

## Measured

Not in `docs/validation-report.json`: the helper solves no fixture rows.
