# brent

Brent's method (the form of scipy brentq): inverse quadratic interpolation, secant and bisection steps. Interpolation steps must stay safely within the bracket and improve on the recent step size; otherwise the bracket is bisected. Each iteration evaluates the function once.

```rust
pub fn brent<T: Float, F: FnMut(T) -> T>(f: F, a: T, b: T, options: &Options<T>) -> Result<Root<T>, Error<T>>
```

## Where this comes from

- source: Brent, R. P. (1973), Algorithms for Minimization Without Derivatives, Prentice-Hall
- locator: ch. 3-4
- read: via
- via: scipy 1.16.3, references of scipy.optimize.brentq in scipy/optimize/_zeros_py.py; the book was not read
- source: scipy.optimize.brentq (BSD-3-Clause), scipy 1.16.3
- locator: docstring of brentq in scipy/optimize/_zeros_py.py
- read: direct

## How we know it is right

- O (high-precision oracle): oracle root (mpmath, 60 digits), tests/fixtures/problems.tsv and problems_f32.tsv; |x - r| <= w + h + 2 ulp — `tests/brent.rs`.
- X (cross-implementation): scipy 1.16.3 brentq and toms748 on scipy's own functions; |x - y| <= w + 2h + 8 eps |y| + 2 ulp — `tests/brent.rs`.
- P (property of the result): the bracket rule of the stop reason (ExactZero, Tolerance, NoProgress), defined in tests/common/replay.rs — `tests/brent.rs`.

## Measured

These numbers come from `docs/validation-report.json`, which the gate regenerates and compares. Each route lists the row with the largest absolute error, its tolerance, and their ratio. O and X measure absolute root errors; P measures the stopping property (bracket width for tolerance or adjacent-float stops, absolute function value for an exact zero).

| type | rows | skipped | evaluations |
| --- | --- | --- | --- |
| f64 | 204 | 0 | 6233 |
| f32 | 193 | 0 | 4445 |

| type | route | worst row | error | tolerance | error / tolerance |
| --- | --- | --- | --- | --- | --- |
| f64 | O | fun7.2 | 3.637e-2 | 3.675e-2 | 0.990 |
| f64 | X_brentq | fun7.2 | 2.999e-2 | 7.349e-2 | 0.408 |
| f64 | X_toms748 | fun7.4 | 4.342e-2 | 7.349e-2 | 0.591 |
| f64 | P | fun6.2 | 1.925e-12 | 2.000e-12 | 0.963 |
| f32 | O | fun7.5 | 8.964e-2 | 9.919e-2 | 0.904 |
| f32 | X_brentq | fun7.5 | 1.009e-1 | 1.984e-1 | 0.509 |
| f32 | X_toms748 | fun7.2 | 6.766e-2 | 1.984e-1 | 0.341 |
| f32 | P | aps.12.16 | 7.629e-6 | 1.383e-5 | 0.552 |
