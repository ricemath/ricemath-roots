# pyrmathroots

**Languages:** [Rust](https://github.com/ricemath/ricemath-roots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-roots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-roots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-roots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-roots/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-roots/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-roots/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-roots/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-roots/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-roots/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-roots/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-roots/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-roots/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-roots/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-roots/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-roots/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-roots/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-roots/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-roots/blob/main/blood/README.md)

Many problems ask this question: for which input does a calculation give zero? This library answers it. The answer is called a root. For example, you know the balance of a loan after 12 months, and you want the interest rate that makes the balance zero. You write the calculation as a function. You give the library an interval where the answer must be. It returns the number that you want. Engineers, scientists and programmers use it. `pyrmathroots` gives you this library in Python. You need no knowledge of Rust.

## Install

```sh
pip install pyrmathroots
```

The package needs Python 3.11 or newer.
Wheels (ready-made packages) are built for these platforms:

- Linux x86_64 and aarch64 (manylinux)
- macOS x86_64 and arm64
- Windows x86_64

| Platform | Package | State |
|---|---|---|
| Linux, macOS, Windows (listed above) | Wheel | On PyPI |
| Other systems with Rust (for example FreeBSD, riscv64, ppc64le) | Source package | Not on PyPI yet |
| Free-threaded Python 3.14t | Wheel for each interpreter | Built by the workflow, not on PyPI yet |

A wheel has no runtime dependency. Import the package with this line:

```python
import pyrmathroots as r
```

Read the [install guide](https://github.com/ricemath/ricemath-roots/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-roots/blob/main/docs/python-wheels.md) and the [notes for Python users](https://github.com/ricemath/ricemath-roots/blob/main/docs/python-notes.md).
The [Python guide](https://github.com/ricemath/ricemath-roots/blob/main/docs/python.md) explains how the package loads its code.

## Quick start

This program finds the positive zero of `x*x - 2` on the interval from 0 to 2.

```python
import pyrmathroots as r

result = r.brent(lambda x: x * x - 2.0, 0.0, 2.0)
print(f"{result.root:.12f}")
```

The output is:

```text
1.414213562373
```

This program shows an error. The function `x*x + 1` is always positive, so the interval has no sign change.

```python
import pyrmathroots as r

try:
    r.brent(lambda x: x * x + 1.0, 0.0, 2.0)
except r.NoSignChangeError as error:
    print("no sign change:", error.f_lo, error.f_hi)
```

The output is:

```text
no sign change: 1.0 5.0
```

## Functions

A **root** is an input for which your function gives zero. An **interval** is the range of numbers between two ends. A **bracket** is an interval where the function has a different sign at each end. A **derivative** is the slope of the function. A **tolerance** is how small the final interval must be. Units: U is the unit of the input `x`, and V is the unit of the output `f(x)`. The library does not check units.

Each function has an f32 form with the suffix `_f32`. It takes the same arguments. It rounds inputs, options and function results to f32 (a smaller, less exact decimal number).

| Function | Use |
|---|---|
| [`bisect`](#bisect) | Find a root in a bracket by halving. |
| [`brent`](#brent) | Find a root in a bracket. The first choice. |
| [`toms748`](#toms748) | Find a root in a bracket with few calls. |
| [`chandrupatla`](#chandrupatla) | Find a root in a bracket with interpolation. |
| [`itp`](#itp) | Find a root in a bracket with a worst-case limit. |
| [`ridders`](#ridders) | Find a root in a bracket with exponential steps. |
| [`newton`](#newton) | Find a root with the slope and a first guess. |
| [`halley`](#halley) | Find a root with two derivatives and a first guess. |
| [`expand_bracket`](#expand_bracket) | Find an interval with a sign change. |
| [`default_options`](#default_options) | Get the default tolerances and iteration limit. |

### `bisect`

- **In plain words:** Finds a root by cutting the interval in half again and again. Use it when you want the simplest and most certain method. It is slow, but it always works on a valid bracket.

- **Call:** `def bisect(f: Fn, a: float, b: float, options: Options | None = None) -> Root`. The f32 form is `bisect_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | `Callable[[float], float]` | takes U, returns V | Your function. | It returns a finite real number. |
  | `a`, `b` | `float` | U | The ends of the interval. | Both finite. Either order. `f(a)` and `f(b)` have opposite signs, or one is 0. |
  | `options` | `Options` or `None` | none | The settings. | `xtol` and `rtol` finite and 0 or more. `max_iter` 1 or more. `None` gives the defaults. |

- **Result:** a `Root`. `root` is in unit U and `value` is in unit V.

  `Root` is a frozen dataclass. Its fields:

  | Field | Type | Unit | Meaning |
  |---|---|---|---|
  | `root` | `float` | U | The root that the solver found. |
  | `value` | `float` | V | The function value at `root`. |
  | `lo`, `hi` | `float` | U | The ends of the final interval. |
  | `iterations` | `int` | count | The number of rounds. |
  | `evaluations` | `int` | count | The number of calls of your function. |
  | `stop` | `Stop` | none | Why the search stopped. |

  `Stop` is an `IntEnum`. `Stop.EXACT_ZERO` means the function was exactly 0. `Stop.TOLERANCE` means the interval met the tolerance. `Stop.NO_PROGRESS` means no step could make the interval smaller. `Stop.NONE` means no stop reason.

  `Options` is a frozen dataclass with the fields `xtol` (unit U), `rtol` (no unit) and `max_iter` (a count). Make a copy with other values by calling `dataclasses.replace(options, xtol=1e-6)`.

- **Errors:**

  - `NoSignChangeError` (base `RootsError`, then `Exception`): `f(a)` and `f(b)` have the same sign and neither is 0. Give an interval with a sign change. `expand_bracket` can find one.
  - `NonFiniteValueError` (base `RootsError`): `f` returned NaN or infinity at `x`. Make `f` return a finite number in the interval.
  - `InvalidInputError` (base `RootsError`): an end or an option is not valid. Read `reason`.
  - `IterationLimitError` (base `RootsError`): the search used `max_iter` rounds. Raise `max_iter` or the tolerances, or use another solver.
  - `TypeError`: `f` returned a value of the wrong type or shape.

- **Example:**

```python
import pyrmathroots as r

result = r.bisect(lambda x: x * x - 2.0, 0.0, 2.0)
print(f"{result.root:.10f} {result.stop.name} {result.evaluations}")
```

The output is:

```text
1.4142135624 TOLERANCE 42
```

- **Method:** Bisection: it halves the interval and keeps the half with the sign change.

### `brent`

- **In plain words:** Finds a root in an interval quickly and safely. Use it as your first choice when you have a bracket and no derivative.

- **Call:** `def brent(f: Fn, a: float, b: float, options: Options | None = None) -> Root`. The f32 form is `brent_f32`, with the same arguments.
- **Inputs:** the same as for `bisect`: `f`, `a`, `b` and `options`.
- **Result:** a `Root`. The fields are the same as for `bisect`.
- **Errors:** the same as for `bisect`: `NoSignChangeError`, `NonFiniteValueError`, `InvalidInputError`, `IterationLimitError` (all based on `RootsError`) and `TypeError`.
- **Example:**

```python
import pyrmathroots as r

result = r.brent(lambda x: x * x - 2.0, 0.0, 2.0)
print(f"{result.root:.10f} {result.stop.name} {result.evaluations}")
```

The output is:

```text
1.4142135624 TOLERANCE 18
```

- **Method:** Brent's method: it uses interpolation and falls back to halving when the interpolation is poor.

### `toms748`

- **In plain words:** Finds a root in an interval with few calls of your function. Use it when each call is slow or costly.

- **Call:** `def toms748(f: Fn, a: float, b: float, options: Options | None = None) -> Root`. The f32 form is `toms748_f32`, with the same arguments.
- **Inputs:** the same as for `bisect`: `f`, `a`, `b` and `options`.
- **Result:** a `Root`. The fields are the same as for `bisect`.
- **Errors:** the same as for `bisect`: `NoSignChangeError`, `NonFiniteValueError`, `InvalidInputError`, `IterationLimitError` (all based on `RootsError`) and `TypeError`.
- **Example:**

```python
import pyrmathroots as r

result = r.toms748(lambda x: x * x - 2.0, 0.0, 2.0)
print(f"{result.root:.10f} {result.stop.name} {result.evaluations}")
```

The output is:

```text
1.4142135624 TOLERANCE 11
```

- **Method:** TOMS 748: it uses higher-order interpolation inside the bracket and keeps the bracket valid.

### `chandrupatla`

- **In plain words:** Finds a root in an interval with a good mix of speed and safety. Use it when you want a method that is quick on smooth functions and still safe on hard ones.

- **Call:** `def chandrupatla(f: Fn, a: float, b: float, options: Options | None = None) -> Root`. The f32 form is `chandrupatla_f32`, with the same arguments.
- **Inputs:** the same as for `bisect`: `f`, `a`, `b` and `options`.
- **Result:** a `Root`. The fields are the same as for `bisect`.
- **Errors:** the same as for `bisect`: `NoSignChangeError`, `NonFiniteValueError`, `InvalidInputError`, `IterationLimitError` (all based on `RootsError`) and `TypeError`.
- **Example:**

```python
import pyrmathroots as r

result = r.chandrupatla(lambda x: x * x - 2.0, 0.0, 2.0)
print(f"{result.root:.10f} {result.stop.name} {result.evaluations}")
```

The output is:

```text
1.4142135624 TOLERANCE 9
```

- **Method:** Chandrupatla's method: it uses quadratic interpolation and falls back to halving.

### `itp`

- **In plain words:** Finds a root in an interval and bounds the work that it needs. Use it when you want a fast method with a firm limit on the number of steps.

- **Call:** `def itp(f: Fn, a: float, b: float, options: Options | None = None) -> Root`. The f32 form is `itp_f32`, with the same arguments.
- **Inputs:** the same as for `bisect`: `f`, `a`, `b` and `options`.
- **Result:** a `Root`. The fields are the same as for `bisect`.
- **Errors:** the same as for `bisect`: `NoSignChangeError`, `NonFiniteValueError`, `InvalidInputError`, `IterationLimitError` (all based on `RootsError`) and `TypeError`.
- **Example:**

```python
import pyrmathroots as r

result = r.itp(lambda x: x * x - 2.0, 0.0, 2.0)
print(f"{result.root:.10f} {result.stop.name} {result.evaluations}")
```

The output is:

```text
1.4142135624 TOLERANCE 11
```

- **Method:** ITP (interpolate, truncate, project): it interpolates, then moves the guess toward the middle of the interval.

### `ridders`

- **In plain words:** Finds a root in an interval with a smooth, steady search. Use it when the function is smooth and you want a simple method that is faster than halving.

- **Call:** `def ridders(f: Fn, a: float, b: float, options: Options | None = None) -> Root`. The f32 form is `ridders_f32`, with the same arguments.
- **Inputs:** the same as for `bisect`: `f`, `a`, `b` and `options`.
- **Result:** a `Root`. The fields are the same as for `bisect`.
- **Errors:** the same as for `bisect`: `NoSignChangeError`, `NonFiniteValueError`, `InvalidInputError`, `IterationLimitError` (all based on `RootsError`) and `TypeError`.
- **Example:**

```python
import pyrmathroots as r

result = r.ridders(lambda x: x * x - 2.0, 0.0, 2.0)
print(f"{result.root:.10f} {result.stop.name} {result.evaluations}")
```

The output is:

```text
1.4142135624 TOLERANCE 14
```

- **Method:** Ridders' method: it uses exponential interpolation and keeps a bracket as a safeguard.

### `newton`

- **In plain words:** Finds a root when you can also give the slope of the function. Use it when the slope is easy to write and you have a good first guess.

- **Call:** `def newton(f: FnD1, a: float, b: float, x0: float, options: Options | None = None) -> Root`. The f32 form is `newton_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | `Callable[[float], tuple[float, float]]` | takes U | Your function. It returns the tuple `(value, d1)`. `d1` has unit V per U. | `value` is finite. |
  | `a`, `b` | `float` | U | The ends of the interval. | Both finite. `f` changes sign between them, or is 0 at one end. |
  | `x0` | `float` | U | The first guess. | Finite, and inside the interval. |
  | `options` | `Options` or `None` | none | The settings. | As for `bisect`. |

- **Result:** a `Root`. The fields are the same as for `bisect`. A zero or infinite derivative is not an error.
- **Errors:** the same as for `bisect`: `NoSignChangeError`, `NonFiniteValueError`, `InvalidInputError` (also when `x0` is not finite or is outside the interval), `IterationLimitError` and `TypeError`.
- **Example:**

```python
import pyrmathroots as r


def f(x):
    return x * x - 2.0, 2.0 * x


result = r.newton(f, 0.0, 2.0, 1.5)
print(f"{result.root:.10f} {result.stop.name} {result.evaluations}")
```

The output is:

```text
1.4142135624 TOLERANCE 36
```

- **Method:** Newton's method: it follows the tangent line, and it uses bisection when a step is refused.

### `halley`

- **In plain words:** Finds a root when you can give the slope and the slope of the slope. Use it when both are easy to write and you want fewer steps.

- **Call:** `def halley(f: FnD2, a: float, b: float, x0: float, options: Options | None = None) -> Root`. The f32 form is `halley_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | `Callable[[float], tuple[float, float, float]]` | takes U | Your function. It returns the tuple `(value, d1, d2)`. `d1` has unit V per U. `d2` has unit V per U squared. | `value` is finite. |
  | `a`, `b` | `float` | U | The ends of the interval. | Both finite. `f` changes sign between them, or is 0 at one end. |
  | `x0` | `float` | U | The first guess. | Finite, and inside the interval. |
  | `options` | `Options` or `None` | none | The settings. | As for `bisect`. |

- **Result:** a `Root`. The fields are the same as for `bisect`. A zero or infinite derivative is not an error.
- **Errors:** the same as for `bisect`: `NoSignChangeError`, `NonFiniteValueError`, `InvalidInputError` (also when `x0` is not finite or is outside the interval), `IterationLimitError` and `TypeError`.
- **Example:**

```python
import pyrmathroots as r


def f(x):
    return x * x - 2.0, 2.0 * x, 2.0


result = r.halley(f, 0.0, 2.0, 1.5)
print(f"{result.root:.10f} {result.stop.name} {result.evaluations}")
```

The output is:

```text
1.4142135624 TOLERANCE 9
```

- **Method:** Halley's method: it uses the first and second derivatives for each step, and it uses bisection when a step is refused.

### `expand_bracket`

- **In plain words:** Looks for an interval with a sign change when you only know a place to start. It makes the interval wider again and again, around the same centre. Use it before `brent` or `bisect`.

- **Call:** `def expand_bracket(f: Fn, a: float, b: float, factor: float = 2.0, max_steps: int = 60) -> Bracket`. The f32 form is `expand_bracket_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | `Callable[[float], float]` | takes U, returns V | Your function. | It returns a finite real number. |
  | `a`, `b` | `float` | U | The start interval. | Both finite. Either order. |
  | `factor` | `float` | none | How much the width grows in each step. 2 doubles it. | Finite and more than 1. |
  | `max_steps` | `int` | count | The largest number of widening steps. 0 only checks the start interval. | 0 or more. Fits in an unsigned 32-bit integer. |

- **Result:** a `Bracket`, a frozen dataclass:

  | Field | Type | Unit | Meaning |
  |---|---|---|---|
  | `lo`, `hi` | `float` | U | The ends of the interval. Give them to a solver. |
  | `f_lo`, `f_hi` | `float` | V | The function values at `lo` and `hi`. |
  | `evaluations` | `int` | count | The number of calls of `f`. |

- **Errors:**

  - `InvalidInputError` (base `RootsError`, then `Exception`): `factor` is not finite or is not more than 1, an end is not finite, or `max_steps` does not fit. Read `reason`.
  - `NonFiniteValueError` (base `RootsError`): `f` returned NaN or infinity at `x`.
  - `NoSignChangeError` (base `RootsError`): no zero and no sign change appeared within `max_steps`. Raise `max_steps` or `factor`, or move the start interval.
  - `TypeError`: `f` returned a value of the wrong type.

- **Example:**

```python
import pyrmathroots as r

bracket = r.expand_bracket(lambda x: x - 5.0, 0.0, 1.0)
print(bracket.lo, bracket.hi, bracket.evaluations)
```

The output is:

```text
-7.5 8.5 10
```

- **Method:** Widening about a fixed centre: each step multiplies the width by `factor`, and it needs two calls of `f`.

### `default_options`

- **In plain words:** Gives you the standard settings. Use it when you have no special need. You can change one field after that.

- **Call:** `def default_options() -> Options`. The f32 form is `default_options_f32() -> Options`.
- **Inputs:** none.
- **Result:** an `Options` (see `bisect`): `xtol` = 2e-12 (unit U), `rtol` = 4 times the machine epsilon of the number type (no unit) and `max_iter` = 100.
- **Errors:** none.
- **Example:**

```python
import pyrmathroots as r

print(r.default_options())
print(r.default_options_f32())
```

The output is:

```text
Options(xtol=2e-12, rtol=8.881784197001252e-16, max_iter=100)
Options(xtol=1.9999999920083944e-12, rtol=4.76837158203125e-07, max_iter=100)
```

- **Method:** It returns fixed values.

### Real root count and isolation

- **In plain words:** These functions count the real roots of a polynomial with whole-number coefficients and find each root.
- **Call:** `count_real_roots(c)`, `count_positive_roots(c)`, `count_negative_roots(c)`, `sign_changes(c)`, `has_multiple_root(c)`, `root_bound(c)`, `count_real_roots_rational(num, den)`, `count_real_roots_in(c, a, b)`, `count_real_roots_in_rational(num, den, a, b)`, `isolate_real_roots(c)`, `refine_real_roots(c, intervals, tolerance)` and `real_roots(c)`.
- **Inputs:** `c` is a list of int, constant term first, degree 30 at most. The input has no unit. The ends `a` and `b` are pairs `(numerator, denominator)`.
- **Result:** The counts are int. `isolate_real_roots` gives a list of `(lo, hi)` intervals. `refine_real_roots` and `real_roots` give a list of `(root, width)` pairs. The roots have the unit of x.
- **Errors:** `InvalidInputError` for an empty list or a degree above 30. `OverflowError` when the exact arithmetic overflows. A count is never wrong.
- **Example:**

```python
import pyrmathroots as r

print(r.count_real_roots([1, -3, 0, 1]))
print(r.real_roots([1, -3, 0, 1])[0][0])
```

The output is:

```text
3
-1.8793852415718169
```

- **Method:** Sturm's theorem with exact integer arithmetic.

Not in this language: attach_derivative, sturm_sequence, square_free_part (their results are 128-bit integers, which the C library does not carry).

## Errors

All solver errors are subclasses of `RootsError`, which is a subclass of `Exception`. Catch `RootsError` for any of them.

| Exception | Built-in base | Cause | Attributes |
|---|---|---|---|
| `RootsError` | `Exception` | The base class of the solver errors. | `status`, `status_name` |
| `NoSignChangeError` | `RootsError` | The solver or the expansion found no sign change. | `lo`, `hi`, `f_lo`, `f_hi` |
| `NonFiniteValueError` | `RootsError` | The function returned NaN or infinity. | `x`, `value` |
| `InvalidInputError` | `RootsError` | An input is not valid. | `reason` |
| `IterationLimitError` | `RootsError` | The solver used all iterations. | `best`, `lo`, `hi`, `iterations`, `evaluations` |
| `LibraryNotFoundError` | `OSError` | The import cannot load the library. | none |

A function result with the wrong shape or type raises `TypeError`. An exception from your function goes back to your code.

This program catches an error and reads its attributes:

```python
import pyrmathroots as r

options = r.Options(xtol=1e-12, rtol=1e-12, max_iter=3)
try:
    r.bisect(lambda x: x * x - 2.0, 0.0, 2.0, options)
except r.IterationLimitError as error:
    print("limit:", error.iterations, error.evaluations)
except r.RootsError as error:
    print("other:", error.status_name)
```

The output is:

```text
limit: 3 5
```

## Number types

Give `int` or `float` values for the numbers. Your function must return real numbers. The f64 forms use 64-bit decimal numbers. The f32 forms round inputs, options and function results to 32-bit decimal numbers, which are less exact. The returned numbers are Python `float` and `int` values.

The default options are `xtol=2e-12`, `rtol=4*EPSILON` of the type and `max_iter=100`. A solver meets the tolerance when the interval width is `<= xtol + rtol * abs(root)`. `max_iter` and `max_steps` must fit in an unsigned 32-bit integer.

The name of a function stays one name, and it takes `float` values. The f32 form has the ending `_f32`, for example `bisect_f32`. The list `docs/number-forms.tsv` has no ratio form and no integer form for any function, so `fractions.Fraction` and `numpy.float32` are not special: each is used as a `float` when it converts, and the result is a `float`. These functions have no Python form, because the C library has no function for them: `batch_kernel`, `bisect_batch`, `chandrupatla_batch`, `attach_derivative` and `work_len`. A batch function takes a list and a callback, `attach_derivative` has a generic length and a dual number, and `work_len` gives a buffer size of the C library.

## Accuracy

The validation report covers the Rust core that does the calculations.
It checks 204 f64 and 193 f32 rows for each solver without derivatives, and for expansion.
It checks 157 f64 and 147 f32 rows for `newton` and for `halley`.
The references are 60-digit mpmath bisection, and SciPy 1.16.3 `brentq` and `toms748`.
Every reported error is in its test tolerance.
This is not an accuracy guarantee for all inputs.
Read the [validation report](https://github.com/ricemath/ricemath-roots/blob/main/docs/validation-report.json).

## Build it yourself

Some sites install only what they build from source, on machines with no internet.
Each release has a source package (`pyrmathroots-<version>.tar.gz`) on PyPI.
It holds the source of every Rust crate that the build needs, in `cargo-vendor/`, and a `.cargo/config.toml` that points to it.

You need:

- Rust 1.85 or newer (`rustc` and `cargo`), and a C linker (`cc`).
- `maturin` 1.7 or newer, and `pip`.

Build and install with no internet:

```bash
tar -xzf pyrmathroots-<version>.tar.gz
export CARGO_NET_OFFLINE=true
pip install --no-index --no-build-isolation pyrmathroots-<version>.tar.gz
```

`--no-build-isolation` needs the `maturin` Python module in the environment.
If you only have the `maturin` program, run `maturin build --release --offline` in the unpacked folder, then `pip install --no-index` the wheel.

To compare the result with the replay, run the replay script from the source repository on the installed package:
`python python/tests/wheel_replay.py <repository> results.tsv <catalog library>`.
It compares each result with the catalog and reports a difference.
The file `VENDORED-CRATES.txt` in the package lists the vendored crates, and each crate folder has its licence texts.

## Release notes

Newest first.

### Python 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

### Python 0.1.1 (2026-12-11)

- First release of `pyrmathroots` on PyPI.
- It gives the root solvers of the Rust core to Python code.

### Rust core 0.1.1 and 0.1.0 (2026-12-08)

- The calculations come from the Rust crate [`ricemath-roots`](https://crates.io/crates/ricemath-roots), releases 0.1.0 and 0.1.1.
- Solvers: bisection, Brent, TOMS 748, Chandrupatla, ITP, Ridders, safeguarded Newton and Halley, and bracket expansion, for `f32` and `f64`.

Read the [full change log](https://github.com/ricemath/ricemath-roots/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-roots/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
