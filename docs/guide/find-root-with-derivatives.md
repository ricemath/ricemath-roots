# Find a root with derivatives

Find a zero of a continuous real function with safeguarded Newton's method or Halley's method. Supply a first derivative for Newton and a second derivative for Halley; root and bracket use the units of `x`.

## Solve with Newton and Halley

Use the [local dependency setup](../../README.md#install-and-find-a-root-with-brents-method). This `Result` function body prints both estimates of the positive zero of `x² - 2` and their residuals. All quantities here are dimensionless.

```rust
use ricemath_roots::{Options, halley, newton};
use std::io::Write;

// x, f(x), and derivatives are dimensionless; x0 = 1 is in [0, 2].
let options = Options::<f64>::default();
let n = newton(|x| (x * x - 2.0, 2.0 * x), 0.0, 2.0, 1.0, &options)?;
let h = halley(|x| (x * x - 2.0, 2.0 * x, 2.0), 0.0, 2.0, 1.0, &options)?;
for root in [n, h] {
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
}
Ok::<(), ricemath_roots::Error<f64>>(())
```

## Supply derivatives in consistent units

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| Closure value | V | Continuous function, finite sampled values | NaN or infinity: `NonFiniteValue`; continuity is not checked |
| First, second derivative | V/U, V/U² | Derivatives at the same `x` as the value | Zero or non-finite derivatives trigger bisection |
| `a, b` | U | Finite, either order; sign change or endpoint zero | Non-finite: `InvalidInput`; no sign change: `NoSignChange` |
| `x0` | U | Finite, inside the closed bracket | `InvalidInput` |
| `xtol, rtol` | U, dimensionless | Finite, at least 0 | `InvalidInput` |
| `max_iter` | iterations | At least 1 | `InvalidInput` |

## Handle errors and check accuracy

The example propagates errors with `?`. Correct arguments on `InvalidInput`, find another bracket on `NoSignChange`, and inspect the domain at the reported `x` on `NonFiniteValue`. On `IterationLimit`, inspect the returned bracket and derivatives before increasing `max_iter`.

Defaults are `xtol = 2e-12`, `rtol = 4 * EPSILON`, `max_iter = 100`. `Tolerance` means `|hi - lo| <= xtol + rtol * |root|`, not a residual bound. `ExactZero` means computed zero; `NoProgress` means adjacent floats.

The [validation report](../validation-report.json) covers 157 f64 and 147 f32 derivative rows per method; all reported O and X errors meet their row tolerances. Newton's selected O error/tolerance is `0.01727506499618836 / 0.037540374755859376` (f64), `0.01727508008480072 / 0.09919204711914062` (f32). Halley's is `0.03336095545139928 / 0.037540374755859376` (f64), `0.03336096554994583 / 0.09919204711914062` (f32). These catalog results do not bound arbitrary functions.

## Keep the bracket safeguard effective

Steps outside the bracket, zero or non-finite derivatives, and insufficient bracket shrinkage cause bisection. A wrong finite derivative is not diagnosed. A sign change across a pole is not a root guarantee. Keep `xtol` in U and derivative units consistent. f32 may stop at adjacent floats; its fixtures compute functions in f64 then round.

## Related

[Newton spec](../../spec/newton.yaml), [Halley spec](../../spec/halley.yaml), [solve without derivatives](find-root-without-derivatives.md), [bisect](find-root-with-bisection.md), and [find a bracket](expand-interval-to-bracket-root.md).
