# Find a root without derivatives

Find a zero of a continuous real function with Brent's method (`brentq` form), using a bracket and no derivatives. The crate assigns no units: if `x` has unit U and `f(x)` has unit V, the root has unit U.

## Solve with Brent's method

Use the [local dependency setup](../../README.md#install-and-find-a-root-with-brents-method). This function body returns `Result`; `?` propagates errors. It prints the positive zero of `x² - 2` and its residual, both dimensionless.

```rust
use ricemath_roots::{Options, brent};
use std::io::Write;

// x and f(x) are dimensionless; the bracket is [0, 2].
let options = Options::<f64>::default();
let root = brent(|x| x * x - 2.0, 0.0, 2.0, &options)?;
assert!((root.root - core::f64::consts::SQRT_2).abs() <= options.tolerance(root.root));
assert!(
    writeln!(
        std::io::stdout(),
        "root = {}, f(root) = {} (dimensionless)",
        root.root,
        root.value
    )
    .is_ok()
);
Ok::<(), ricemath_roots::Error<f64>>(())
```

## Supply a valid bracket and tolerances

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `f(x)` | V | Continuous on the bracket; finite sampled values | NaN or infinity: `NonFiniteValue`; continuity is not checked |
| `a, b` | U | Finite, either order; opposite signs or endpoint zero | Non-finite: `InvalidInput`; equal nonzero signs: `NoSignChange` |
| `xtol, rtol` | U, dimensionless | Finite, at least 0 | `InvalidInput` |
| `max_iter` | iterations | At least 1 | `InvalidInput` |

## Handle errors and check accuracy

For `InvalidInput`, correct the arguments. For `NoSignChange`, choose another interval or expand it. For `NonFiniteValue`, inspect `x` and the function domain. For `IterationLimit`, inspect its last bracket before increasing `max_iter`. The example propagates all errors to its caller.

Defaults are `xtol = 2e-12`, `rtol = 4 * EPSILON`, `max_iter = 100`. `Stop::Tolerance` requires `|hi - lo| <= xtol + rtol * |root|`; this controls bracket width, not residual size. `ExactZero` means computed zero; `NoProgress` means adjacent floats.

The [validation report](../validation-report.json) covers 204 f64 and 193 f32 rows for each derivative-free solver. All reported O and X errors meet their row tolerances. For Brent, the selected O row reports error/tolerance `0.03636589069047089 / 0.03674683837890625` (f64) and `0.08963584899902344 / 0.09919204711914062` (f32). These are catalog results, not bounds for arbitrary functions; see the [Brent spec](../../spec/brent.yaml).

## Avoid poles and precision mistakes

A sign change across a pole does not establish a root. Even-multiplicity roots can lack a sign change. The solver finds one zero, not every zero. Keep `xtol` in the units of `x`. f32 uses its own epsilon and may reach adjacent floats before a small absolute tolerance; the f32 fixtures evaluate in f64 then round.

## Related

[Bisect a bracket](find-root-with-bisection.md), [use derivatives](find-root-with-derivatives.md), or [expand an interval](expand-interval-to-bracket-root.md). Other functions with the same call shape are [TOMS Algorithm 748, Alefeld–Potra–Shi (1995)](../../spec/toms748.yaml), [Chandrupatla (1997)](../../spec/chandrupatla.yaml), [ITP, Oliveira–Takahashi (2020)](../../spec/itp.yaml), and [Ridders (1979)](../../spec/ridders.yaml). [Brent (1973)](../../spec/brent.yaml) combines interpolation and bisection.
