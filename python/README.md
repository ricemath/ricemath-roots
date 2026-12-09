# pyrmathroots

`pyrmathroots` finds a root (a zero) of a real function of one variable.
It is for engineers and scientists who write Python.
It uses bisection, Brent, TOMS 748, Chandrupatla, ITP, Ridders, Newton and Halley methods.
It also expands an interval to find a sign change.

## Install

```sh
pip install pyrmathroots
```

The package needs Python 3.11 or newer.
Wheels are built for these platforms:

- Linux x86_64 and aarch64 (manylinux)
- macOS x86_64 and arm64
- Windows x86_64

A wheel has no runtime dependency.
Read the [install guide](https://github.com/ricemath/ricemath-roots/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-roots/blob/main/docs/python-wheels.md) and the [notes for Python users](https://github.com/ricemath/ricemath-roots/blob/main/docs/python-notes.md).

## Example

This example finds the positive zero of `x*x - 2` on the interval from 0 to 2.

```python
import pyrmathroots as r

result = r.brent(lambda x: x * x - 2.0, 0.0, 2.0)
print(f"{result.root:.12f}")
```

The output is:

```text
1.414213562373
```

## What you can calculate

Each function has an f64 form and an f32 form with the suffix `_f32`.

| Group | Functions | Use |
|---|---|---|
| Without derivatives | `bisect`, `brent`, `toms748`, `chandrupatla`, `itp`, `ridders` | Find a root in a bracket. |
| With derivatives | `newton`, `halley` | Find a root with derivatives and a start value. |
| Bracket expansion | `expand_bracket` | Find an interval with a sign change. |
| Options | `default_options` | Get the default tolerances and iteration limit. |

The f32 names are `bisect_f32`, `brent_f32`, `toms748_f32`, `chandrupatla_f32`, `itp_f32`,
`ridders_f32`, `newton_f32`, `halley_f32`, `expand_bracket_f32` and `default_options_f32`.

- Solvers without derivatives take `(f, a, b, options=None)` and return `Root`.
- `newton` and `halley` take `(f, a, b, x0, options=None)`. Put `x0` inside the bracket.
- For `newton`, your function returns the tuple `(value, d1)`.
- For `halley`, your function returns the tuple `(value, d1, d2)`.
- `expand_bracket(f, a, b, factor=2.0, max_steps=60)` returns `Bracket`.

You can give the ends of the interval in either order.
A solver needs a sign change or a zero at one end.
Make sure that the function is continuous and has no pole in the interval.

The default options are `xtol=2e-12`, `rtol=4*EPSILON` of the type and `max_iter=100`.
A solver meets the tolerance when the bracket width is `<= xtol + rtol * abs(root)`.

## Errors and number types

Give `int` or `float` values for the numbers.
Your function must return real numbers.
The f32 functions round inputs, options and function results to f32.
The returned numbers are Python floats and integers.

`factor` must be more than 1.
`max_iter` must be 1 or more.
`max_iter` and `max_steps` must fit in an unsigned 32-bit integer.

A failed call raises an exception:

| Exception | Cause | Fields |
|---|---|---|
| `RootsError` | This is the base class of the solver errors. | `status`, `status_name` |
| `NoSignChangeError` | The solver or the expansion found no sign change. | `lo`, `hi`, `f_lo`, `f_hi` |
| `NonFiniteValueError` | The function returned NaN or infinity. | `x`, `value` |
| `InvalidInputError` | An input is not valid. | `reason` |
| `IterationLimitError` | The solver used all iterations. | `best`, `lo`, `hi`, `iterations`, `evaluations` |
| `LibraryNotFoundError` | The import cannot load the library. It is an `OSError`. | none |

A function result with the wrong shape or type raises `TypeError`.
An exception from your function goes back to your code.

## Accuracy

The validation report covers the Rust core that does the calculations.
It checks 204 f64 and 193 f32 rows for each solver without derivatives, and for expansion.
It checks 157 f64 and 147 f32 rows for `newton` and for `halley`.
The references are 60-digit mpmath bisection, and SciPy 1.16.3 `brentq` and `toms748`.
Every reported error is in its test tolerance.
This is not an accuracy guarantee for all inputs.
Read the [validation report](https://github.com/ricemath/ricemath-roots/blob/main/docs/validation-report.json).

## Rust core

The package calls the Rust crate [`ricemath-roots`](https://crates.io/crates/ricemath-roots).
For more data about the Python functions, read the
[Python guide](https://github.com/ricemath/ricemath-roots/blob/main/docs/python.md).

## Licence

`MIT OR Apache-2.0`
