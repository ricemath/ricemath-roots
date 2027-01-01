# Numbers with an uncertainty

This library has no call that takes an uncertainty. No function takes a standard deviation (`std_dev`) for an input, and none takes an array of standard deviations beside the data. Each function takes plain numbers and returns plain numbers.

## Start with a plain call

This call finds the positive zero of `x² - 2`. The inputs and the root are dimensionless numbers.

```rust
use ricemath_roots::{Options, brent};

let options = Options::<f64>::default();
let root = brent(|x| x * x - 2.0, 0.0, 2.0, &options)?;
assert!((root.root - core::f64::consts::SQRT_2).abs() <= options.tolerance(root.root));
Ok::<(), ricemath_roots::Error<f64>>(())
```

## Without uncertainty nothing changes

Every function works as in the call above. No setting, result field or error value depends on an uncertainty, so the plain call is the only form there is. A `std_dev` of 0 (an exact number) is therefore not a case here: there is nothing to pass.

## Why there is no uncertainty call

A first-order rule for a root `x = x(p)` needs the derivative `dF/dp` of the function with respect to each parameter. The library cannot find that derivative for a function that you supply as a closure. Use the derivative-based solvers and the `attach_derivative` helper for one unknown when you need it, and combine the result with your own standard deviations.
