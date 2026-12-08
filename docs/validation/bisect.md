# bisect

Halve a bracket with a sign change until it meets the tolerance rule of Options. Each iteration evaluates the midpoint and keeps the half with a sign change. The estimate is the bracket end with the smaller absolute function value.

```rust
pub fn bisect<T: Float, F: FnMut(T) -> T>(f: F, a: T, b: T, options: &Options<T>) -> Result<Root<T>, Error<T>>
```

## Where this comes from

- source: classical bisection method (no source text)
- locator: missing
- read: none

## How we know it is right

- O (high-precision oracle): oracle root (mpmath, 60 digits), tests/fixtures/problems.tsv and problems_f32.tsv; |x - r| <= w + h + 2 ulp — `tests/bisect.rs`.
- X (cross-implementation): scipy 1.16.3 brentq and toms748 on scipy's own functions; |x - y| <= w + 2h + 8 eps |y| + 2 ulp — `tests/bisect.rs`.
- P (property of the result): the bracket rule of the stop reason (ExactZero, Tolerance, NoProgress), defined in tests/common/replay.rs — `tests/bisect.rs`.

## Measured

These numbers come from `docs/validation-report.json`, which the gate regenerates and compares. Each route lists the row with the largest absolute error, its tolerance, and their ratio. O and X measure absolute root errors; P measures the stopping property (bracket width for tolerance or adjacent-float stops, absolute function value for an exact zero).

| type | rows | skipped | evaluations |
| --- | --- | --- | --- |
| f64 | 204 | 0 | 9492 |
| f32 | 193 | 0 | 6156 |

| type | route | worst row | error | tolerance | error / tolerance |
| --- | --- | --- | --- | --- | --- |
| f64 | O | fun7.2 | 3.125e-2 | 3.675e-2 | 0.850 |
| f64 | X_brentq | fun7.4 | 4.072e-2 | 7.349e-2 | 0.554 |
| f64 | X_toms748 | fun7.4 | 1.963e-2 | 7.349e-2 | 0.267 |
| f64 | P | aps.02.07 | 1.933e-12 | 2.064e-12 | 0.936 |
| f32 | O | fun7.5 | 9.766e-2 | 9.919e-2 | 0.985 |
| f32 | X_brentq | fun7.4 | 9.443e-2 | 1.984e-1 | 0.476 |
| f32 | X_toms748 | fun7.5 | 1.213e-1 | 1.984e-1 | 0.612 |
| f32 | P | aps.12.16 | 1.144e-5 | 1.383e-5 | 0.828 |
