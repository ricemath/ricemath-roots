# ridders

Ridders' method: the midpoint and an exponential correction. Each iteration evaluates the midpoint, then a correction if it is representable inside the retained half bracket. A degenerate fit uses only bisection.

```rust
pub fn ridders<T: Float, F: FnMut(T) -> T>(f: F, a: T, b: T, options: &Options<T>) -> Result<Root<T>, Error<T>>
```

## Where this comes from

- source: Ridders, C. F. J. (1979), A New Algorithm for Computing a Single Root of a Real Continuous Function, IEEE Trans. Circuits Systems 26, 979-980
- work: ridders1979
- locator: missing
- read: via
- via: scipy 1.16.3, references of scipy.optimize.ridder in scipy/optimize/_zeros_py.py; the paper was not read

## How we know it is right

- O (high-precision oracle): oracle root (mpmath, 60 digits), tests/fixtures/problems.tsv and problems_f32.tsv; |x - r| <= w + h + 2 ulp — `tests/ridders.rs`.
- X (cross-implementation): scipy 1.16.3 brentq and toms748 on scipy's own functions; |x - y| <= w + 2h + 8 eps |y| + 2 ulp — `tests/ridders.rs`.
- P (property of the result): the bracket rule of the stop reason (ExactZero, Tolerance, NoProgress), defined in tests/common/replay.rs — `tests/ridders.rs`.

## Measured

These numbers come from `docs/validation-report.json`, which the gate regenerates and compares. Each route lists the row with the largest absolute error, its tolerance, and their ratio. O and X measure absolute root errors; P measures the s <<cut 114 chars by kit>>

| type | rows | skipped | evaluations |
| --- | --- | --- | --- |
| f64 | 204 | 0 | 5701 |
| f32 | 193 | 0 | 4251 |

| type | route | worst row | error | tolerance | error / tolerance |
| --- | --- | --- | --- | --- | --- |
| f64 | O | fun7.2 | 2.733e-2 | 3.675e-2 | 0.744 |
| f64 | X_brentq | fun7.4 | 3.752e-2 | 7.349e-2 | 0.511 |
| f64 | X_toms748 | fun7.5 | 4.406e-2 | 7.349e-2 | 0.599 |
| f64 | P | fun5.2 | 1.997e-12 | 2.000e-12 | 0.999 |
| f32 | O | aps.13.00 | 8.290e-2 | 9.919e-2 | 0.836 |
| f32 | X_brentq | aps.13.00 | 9.835e-2 | 1.984e-1 | 0.496 |
| f32 | X_toms748 | fun7.1 | 8.318e-2 | 1.984e-1 | 0.419 |
| f32 | P | fun3.1 | 1.431e-6 | 1.431e-6 | 1.000 |

KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 89 bytes)
