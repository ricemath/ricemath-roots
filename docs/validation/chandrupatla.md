# chandrupatla

Chandrupatla's hybrid of inverse quadratic interpolation and bisection. Inverse quadratic interpolation is used when normalized coordinates satisfy the admissibility condition; otherwise the next point is the midpoint. The estimate is the bracket end with the smaller absolute function value.

```rust
pub fn chandrupatla<T: Float, F: FnMut(T) -> T>(f: F, a: T, b: T, options: &Options<T>) -> Result<Root<T>, Error<T>>
```

## Where this comes from

- source: Chandrupatla, T. R. (1997), A new hybrid quadratic/bisection algorithm for finding the zero of a nonlinear function without using derivatives, Advances in Engineering Software 28(3), 145-149
- work: chandrupatla1997
- locator: missing
- read: via
- via: scipy 1.16.3, references of scipy/optimize/_chandrupatla.py (doi 10.1016/s0965-9978(96)00051-8 as given there); the paper was not read

## How we know it is right

- O (high-precision oracle): oracle root (mpmath, 60 digits), tests/fixtures/problems.tsv and problems_f32.tsv; |x - r| <= w + h + 2 ulp — `tests/chandrupatla.rs`.
- X (cross-implementation): scipy 1.16.3 brentq and toms748 on scipy's own functions; |x - y| <= w + 2h + 8 eps |y| + 2 ulp — `tests/chandrupatla.rs`.
- P (property of the result): the bracket rule of the stop reason (ExactZero, Tolerance, NoProgress), defined in tests/common/replay.rs — `tests/chandrupatla.rs`.

## Measured

These numbers come from `docs/validation-report.json`, which the gate regenerates and compares. Each route lists the row with the largest absolute error, its tolerance, and their ratio. O and X measure absolute root errors; P measures the stopping property (bracket width for tolerance or adjacent-float stops, absolute function value for an exact zero).

| type | rows | skipped | evaluations |
| --- | --- | --- | --- |
| f64 | 204 | 0 | 4186 |
| f32 | 193 | 0 | 3340 |

| type | route | worst row | error | tolerance | error / tolerance |
| --- | --- | --- | --- | --- | --- |
| f64 | O | fun7.3 | 2.563e-2 | 3.675e-2 | 0.697 |
| f64 | X_brentq | fun7.3 | 4.267e-2 | 7.349e-2 | 0.581 |
| f64 | X_toms748 | fun7.3 | 4.650e-2 | 7.349e-2 | 0.633 |
| f64 | P | aps.15.09 | 1.839e-12 | 2.000e-12 | 0.919 |
| f32 | O | fun7.5 | 6.765e-2 | 9.919e-2 | 0.682 |
| f32 | X_brentq | fun7.5 | 7.894e-2 | 1.984e-1 | 0.398 |
| f32 | X_toms748 | fun7.4 | 6.679e-2 | 1.984e-1 | 0.337 |
| f32 | P | aps.12.10 | 5.722e-6 | 8.106e-6 | 0.706 |
