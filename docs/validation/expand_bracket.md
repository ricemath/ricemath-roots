# expand_bracket

Widen an interval around its centre by a factor until the function changes sign. The ends may be in either order. An initial zero or sign change needs no expansion; otherwise each step evaluates both newly expanded ends.

```rust
pub fn expand_bracket<T: Float, F: FnMut(T) -> T>(f: F, a: T, b: T, factor: T, max_steps: u32) -> Result<Bracket<T>, Error<T>>
```

## Where this comes from

- source: scipy.optimize _bracket_root (BSD-3-Clause), scipy 1.16.3
- locator: scipy/optimize/_bracket.py, signature and parameter text (behaviour reference)
- read: direct

## How we know it is right

- O (high-precision oracle): oracle root (mpmath, 60 digits) of the bisection run on the expanded bracket; |x - r| <= w + h + 2 ulp — `tests/bracket.rs`.
- X (cross-implementation): scipy brentq and toms748 values of the same rows; |x - y| <= w + 2h + 8 eps |y| + 2 ulp — `tests/bracket.rs`.
- P (property of the result): the returned bracket contains a sign change (or a zero at an end) and its values are f at its ends — `tests/bracket.rs`.

## Measured

These numbers come from `docs/validation-report.json`, which the gate regenerates and compares. Each route lists the row with the largest absolute error, its tolerance, and their ratio. O and X measure absolute root errors; P measures the stopping property (bracket width for tolerance or adjacent-float stops, absolute function value for an exact zero). The report labels this run `expand_bracket+bisect`: counts include expansion and subsequent bisection, and the route errors describe the bisection result. Rows without a usable interior expansion seed are skipped.

| type | rows | skipped | evaluations |
| --- | --- | --- | --- |
| f64 | 204 | 0 | 7436 |
| f32 | 193 | 0 | 5339 |

| type | route | worst row | error | tolerance | error / tolerance |
| --- | --- | --- | --- | --- | --- |
| f64 | O | fun1.4 | 4.152e-13 | 1.135e-12 | 0.366 |
| f64 | X_brentq | fun7.4 | 3.583e-2 | 7.349e-2 | 0.488 |
| f64 | X_toms748 | fun7.4 | 2.451e-2 | 7.349e-2 | 0.334 |
| f64 | P | aps.02.08 | 2.061e-12 | 2.080e-12 | 0.991 |
| f32 | O | fun3.5 | 4.768e-7 | 1.669e-6 | 0.286 |
| f32 | X_brentq | fun7.4 | 3.583e-2 | 1.984e-1 | 0.181 |
| f32 | X_toms748 | fun7.4 | 2.451e-2 | 1.984e-1 | 0.124 |
| f32 | P | fun1.4 | 9.537e-7 | 9.988e-7 | 0.955 |
