# Expand an interval to bracket a root

Find a sign change before root finding with `expand_bracket`, which widens an interval about its fixed centre. Interval ends have the units of `x`; the growth factor is dimensionless.

## Expand, then solve with bisection

Use the [local dependency setup](../../README.md#install-and-find-a-root-with-brents-method). This `Result` function body prints the zero of `x - 2` and its residual, both dimensionless. Expansion returns an interval, so a solver must refine it.

```rust
use ricemath_roots::{Options, bisect, expand_bracket};
use std::io::Write;

// x and f(x) are dimensionless; start with [0, 1], factor 2, at most 4 steps.
let f = |x: f64| x - 2.0;
let bracket = expand_bracket(f, 0.0, 1.0, 2.0, 4)?;
assert!(bracket.f_lo <= 0.0 && bracket.f_hi >= 0.0);
let options = Options::<f64>::default();
let root = bisect(f, bracket.lo, bracket.hi, &options)?;
assert!((root.root - 2.0).abs() <= options.tolerance(root.root));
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

## Bound interval growth

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `f(x)` | V | Continuous on the searched interval; finite sampled values | NaN or infinity: `NonFiniteValue`; continuity is not checked |
| `a, b` | U | Finite, either order | Non-finite: `InvalidInput`; equal ends cannot widen |
| `factor` | dimensionless | Finite, greater than 1 | `InvalidInput` |
| `max_steps` | expansions | `u32`, including 0 to check only the initial interval | Budget exhausted without sign change or zero: `NoSignChange` |
| Solver `xtol, rtol` | U, dimensionless | Finite, at least 0 | `InvalidInput` |
| Solver `max_iter` | iterations | At least 1 | `InvalidInput` |

## Handle errors and check accuracy

The example propagates errors with `?`. On `NoSignChange`, choose another interval or increase `max_steps` within the function domain. On `InvalidInput`, check ends, factor, and overflow of expanded ends. On `NonFiniteValue`, inspect the reported `x`. The subsequent solver can return `IterationLimit`; inspect its bracket before increasing its budget.

Expansion guarantees a sampled sign change or endpoint zero, not a root accuracy. The [validation report](../validation-report.json) measures `expand_bracket+bisect` on 204 f64 and 193 f32 rows. Selected O error/tolerance is `4.1522341120980855e-13 / 1.134567361552171e-12` (f64) and `4.76837158203125e-7 / 1.6689300546000722e-6` (f32). All reported O and X errors meet their row tolerances; these are catalog results, not general bounds.

Bisection defaults are `xtol = 2e-12`, `rtol = 4 * EPSILON`, `max_iter = 100`. `Tolerance` requires `|hi - lo| <= xtol + rtol * |root|`; `ExactZero` means computed zero; `NoProgress` means adjacent floats.

## Avoid invalid domains and stalled intervals

An initial zero or sign change needs no expansion. Equal ends cannot widen. Each step uses two function evaluations; the bound is `2 + 2 * max_steps`. Expansion may cross a pole or overflow; restrict the interval to a continuous domain. In f32, rounding can prevent widening; a larger budget cannot recover lost precision. Keep solver `xtol` in U.

## Related

[Expansion spec](../../spec/expand_bracket.yaml), [refine without derivatives](find-root-without-derivatives.md), [bisection](find-root-with-bisection.md), and [use derivatives](find-root-with-derivatives.md).
