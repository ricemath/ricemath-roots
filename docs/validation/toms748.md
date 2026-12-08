# toms748

Algorithm 748 of Alefeld, Potra and Shi: inverse cubic interpolation and double-length secant steps. Two interpolation steps per cycle are followed by a double-length secant step. Bisection follows when the cycle has not halved the bracket.

```rust
pub fn toms748<T: Float, F: FnMut(T) -> T>(f: F, a: T, b: T, options: &Options<T>) -> Result<Root<T>, Error<T>>
```

## Where this comes from

- source: Alefeld, G. E., Potra, F. A. and Shi, Y. (1995), Algorithm 748: Enclosing Zeros of Continuous Functions, ACM Trans. Math. Softw. 21(3)
- locator: missing
- read: via
- via: scipy 1.16.3, source list of scipy/optimize/_tstutils.py (doi 10.1145/210089.210111 as given there); the paper was not read

## How we know it is right

- O (high-precision oracle): oracle root (mpmath, 60 digits), tests/fixtures/problems.tsv and problems_f32.tsv; |x - r| <= w + h + 2 ulp — `tests/toms748.rs`.
- X (cross-implementation): scipy 1.16.3 brentq and toms748 on scipy's own functions; |x - y| <= w + 2h + 8 eps |y| + 2 ulp — `tests/toms748.rs`.
- P (property of the result): the bracket rule of the stop reason (ExactZero, Tolerance, NoProgress), defined in tests/common/replay.rs — `tests/toms748.rs`.

## Measured

These numbers come from `docs/validation-report.json`, which the gate regenerates and compares. Each route lists the row with the largest absolute error, its tolerance, and their ratio. O and X measure absolute root errors; P measures the s <<cut 114 chars by kit>>

| type | rows | skipped | evaluations |
| --- | --- | --- | --- |
| f64 | 204 | 0 | 6017 |
| f32 | 193 | 0 | 4311 |

| type | route | worst row | error | tolerance | error / tolerance |
| --- | --- | --- | --- | --- | --- |
| f64 | O | fun7.3 | 3.563e-2 | 3.675e-2 | 0.970 |
| f64 | X_brentq | fun7.4 | 4.415e-2 | 7.349e-2 | 0.601 |
| f64 | X_toms748 | fun7.2 | 5.410e-2 | 7.349e-2 | 0.736 |
| f64 | P | fun6.2 | 1.935e-12 | 2.000e-12 | 0.968 |
| f32 | O | fun7.5 | 8.964e-2 | 9.919e-2 | 0.904 |
| f32 | X_brentq | fun7.5 | 1.009e-1 | 1.984e-1 | 0.509 |
| f32 | X_toms748 | fun7.2 | 1.029e-1 | 1.984e-1 | 0.519 |
| f32 | P | aps.12.03 | 1.431e-6 | 2.384e-6 | 0.600 |

KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 89 bytes)
