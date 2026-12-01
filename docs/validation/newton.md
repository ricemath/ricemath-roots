# newton

Newton's method with a bracket safeguard (refused steps become bisection steps). The closure returns the function value and first derivative in one evaluation. The starting point must be finite and inside the closed bracket; zero or nonfinite derivatives cause bisection.

```rust
pub fn newton<T: Float, F: FnMut(T) -> (T, T)>(f: F, a: T, b: T, x0: T, options: &Options<T>) -> Result<Root<T>, Error<T>>
```

## Where this comes from

- source: Newton's method (classical, no source text)
- locator: missing
- read: none
- source: scipy.optimize.newton (BSD-3-Clause), scipy 1.16.3
- locator: scipy/optimize/_zeros_py.py, function newton (behaviour reference)
- read: direct

## How we know it is right

- O (high-precision oracle): oracle root (mpmath, 60 digits), tests/fixtures/problems.tsv and problems_f32.tsv; |x - r| <= w + h + 2 ulp — `tests/newton.rs`.
- X (cross-implementation): scipy 1.16.3 brentq and toms748 on scipy's own functions; |x - y| <= w + 2h + 8 eps |y| + 2 ulp — `tests/newton.rs`.
- P (property of the result): the bracket rule of the stop reason (ExactZero, Tolerance, NoProgress), defined in tests/common/replay.rs — `tests/newton.rs`.

## Measured

These numbers come from `docs/validation-report.json`, which the gate regenerates and compares. Each route lists the row with the largest absolute error, its tolerance, and their ratio. O and X measure absolute root errors; P measures the stopping property (bracket width for tolerance or adjacent-float stops, absolute function value for an exact zero). Rows without usable derivatives or an interior starting point are skipped.

| type | rows | skipped | evaluations |
| --- | --- | --- | --- |
| f64 | 157 | 47 | 5515 |
| f32 | 147 | 46 | 3542 |

| type | route | worst row | error | tolerance | error / tolerance |
| --- | --- | --- | --- | --- | --- |
| f64 | O | aps.13.00 | 1.728e-2 | 3.754e-2 | 0.460 |
| f64 | X_brentq | aps.13.00 | 3.272e-2 | 7.508e-2 | 0.436 |
| f64 | X_toms748 | aps.13.00 | 1.705e-2 | 7.508e-2 | 0.227 |
| f64 | P | aps.02.06 | 1.897e-12 | 2.050e-12 | 0.926 |
| f32 | O | aps.13.00 | 1.728e-2 | 9.919e-2 | 0.174 |
| f32 | X_brentq | aps.13.00 | 3.272e-2 | 1.984e-1 | 0.165 |
| f32 | X_toms748 | aps.13.00 | 1.705e-2 | 1.984e-1 | 0.086 |
| f32 | P | aps.01.00 | 4.768e-7 | 9.038e-7 | 0.528 |
