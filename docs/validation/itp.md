# itp

The ITP method with kappa1 = 0.2 / (b - a), kappa2 = 2, n0 = 1. Interpolation, truncation and projection choose the next point inside the bracket. Each iteration evaluates the function once, and the estimate is the bracket end with the smal <<cut 28 chars by kit>>

```rust
pub fn itp<T: Float, F: FnMut(T) -> T>(f: F, a: T, b: T, options: &Options<T>) -> Result<Root<T>, Error<T>>
```

## Where this comes from

- source: Oliveira, I. F. D. and Takahashi, R. H. C. (2020), the ITP method, ACM Trans. Math. Softw.
- work: oliveira2020
- locator: missing
- read: via
- via: the ricemath plan (domains/num-numerics-core.md and the seed brief); title, volume and doi missing; the paper was not read

## How we know it is right

- O (high-precision oracle): oracle root (mpmath, 60 digits), tests/fixtures/problems.tsv and problems_f32.tsv; |x - r| <= w + h + 2 ulp — `tests/itp.rs`.
- X (cross-implementation): scipy 1.16.3 brentq and toms748 on scipy's own functions; |x - y| <= w + 2h + 8 eps |y| + 2 ulp — `tests/itp.rs`.
- P (property of the result): the bracket rule of the stop reason (ExactZero, Tolerance, NoProgress), defined in tests/common/replay.rs — `tests/itp.rs`.

## Measured

These numbers come from `docs/validation-report.json`, which the gate regenerates and compares. Each route lists the row with the largest absolute error, its tolerance, and their ratio. O and X measure absolute root errors; P measures the s <<cut 114 chars by kit>>

| type | rows | skipped | evaluations |
| --- | --- | --- | --- |
| f64 | 204 | 0 | 5467 |
| f32 | 193 | 0 | 4128 |

| type | route | worst row | error | tolerance | error / tolerance |
| --- | --- | --- | --- | --- | --- |
| f64 | O | aps.13.00 | 3.079e-2 | 3.754e-2 | 0.820 |
| f64 | X_brentq | fun7.5 | 4.132e-2 | 7.349e-2 | 0.562 |
| f64 | X_toms748 | fun7.2 | 3.608e-2 | 7.349e-2 | 0.491 |
| f64 | P | fun1.4 | 2.000e-12 | 2.002e-12 | 0.999 |
| f32 | O | fun7.2 | 8.298e-2 | 9.919e-2 | 0.837 |
| f32 | X_brentq | fun7.2 | 8.936e-2 | 1.984e-1 | 0.450 |
| f32 | X_toms748 | fun7.2 | 1.048e-1 | 1.984e-1 | 0.528 |
| f32 | P | aps.12.10 | 7.629e-6 | 8.106e-6 | 0.941 |

KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 93 bytes)
