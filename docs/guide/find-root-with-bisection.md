# Find a root with bisection

Find a zero of a continuous real function by bisection, repeatedly halving a bracket with a sign change. Root and bracket ends use the units of `x`; no derivatives are needed.

## Bisect a bracket with f32

Use the [local dependency setup](../../README.md#install-and-find-a-root-with-brents-method). This `Result` function body prints the positive zero of `x² - 2` and its residual. Both are dimensionless; use f64 throughout to select double precision.

```rust
use ricemath_roots::{Options, bisect};
use std::io::Write;

// x and f(x) are dimensionless; reversed ends are accepted, also for f32.
let options = Options::<f32>::default();
let root = bisect(|x| x * x - 2.0, 2.0, 0.0, &options)?;
assert!((root.root - core::f32::consts::SQRT_2).abs() <= options.tolerance(root.root));
assert!(root.bracket.0 <= root.root && root.root <= root.bracket.1);
assert!(
    writeln!(
        std::io::stdout(),
        "root = {}, f(root) = {} (dimensionless)",
        root.root,
        root.value
    )
    .is_ok()
);
Ok::<(), ricemath_roots::Error<f32>>(())
```

## Supply a bracket and an iteration budget

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `f(x)` | V | Continuous on the bracket; finite sampled values | NaN or infinity: `NonFiniteValue`; continuity is not checked |
| `a, b` | U | Finite, either order; opposite signs or endpoint zero | Non-finite: `InvalidInput`; equal nonzero signs: `NoSignChange` |
| `xtol, rtol` | U, dimensionless | Finite, at least 0 | `InvalidInput` |
| `max_iter` | iterations | At least 1 | `InvalidInput` |

## Handle errors and check accuracy

The example propagates errors with `?`. Correct arguments on `InvalidInput`; choose another bracket or expand on `NoSignChange`. Inspect the function domain at the reported `x` on `NonFiniteValue`. On `IterationLimit`, inspect its last bracket, then increase `max_iter` if appropriate.

Defaults are `xtol = 2e-12`, `rtol = 4 * EPSILON`, `max_iter = 100`. `Stop::Tolerance` means `|hi - lo| <= xtol + rtol * |root|`. `ExactZero` means computed zero; `NoProgress` means adjacent floats. Bracket tolerance does not bound the residual.

The [validation report](../validation-report.json) covers 204 f64 and 193 f32 bisection rows. Selected O error/tolerance is `0.03125 / 0.03674683837890625` (f64) and `0.09765625 / 0.09919204711914062` (f32). All reported O and X errors meet their row tolerances. These catalog results are not general accuracy bounds; see the [bisection spec](../../spec/bisect.yaml).

## Recognize endpoint zeros and precision limits

An endpoint zero succeeds immediately, including equal ends at a zero. Equal nonzero ends have no sign change. A sign change across a pole does not establish a root. f32 uses its own epsilon and may stop at adjacent floats; smaller `xtol` cannot add precision. Its fixtures evaluate in f64 then round. Keep `xtol` in U and `rtol` dimensionless.

## Related

[Brent and other derivative-free solvers](find-root-without-derivatives.md), [Newton and Halley](find-root-with-derivatives.md), and [expand an interval](expand-interval-to-bracket-root.md).
