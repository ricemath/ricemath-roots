# ricemath-roots

**Languages:** [Rust](https://github.com/ricemath/ricemath-roots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-roots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-roots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-roots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-roots/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-roots/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-roots/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-roots/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-roots/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-roots/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-roots/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-roots/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-roots/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-roots/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-roots/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-roots/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-roots/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-roots/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-roots/blob/main/blood/README.md)

Many problems ask this question: for which input does a calculation give zero? This library answers it. The answer is called a root. For example, you know the balance of a loan after 12 months, and you want the interest rate that makes the balance zero. You write the calculation as a function. You give the library an interval where the answer must be. It returns the number that you want. Engineers, scientists and programmers use it. It works in Rust, and the pages of other languages show the same functions.

This crate is the Rust version.
It contains bisection, Brent, TOMS 748, Chandrupatla, ITP and Ridders methods.
It also contains safeguarded Newton and Halley methods, and bracket expansion.

- [Excel add-in](docs/excel.md)
- [Excel XLL](docs/excel-xll.md)
- `no_std`: turn off the default `std` feature to use the crate without the standard library.
- No allocation: the library allocates nothing.
- No unsafe code in the default build.
- `f32` and `f64`, through the sealed `Float` trait.
- Same bits on every platform: all transcendental operations use `libm`.

## Install

For Perl, run `cpanm Math::RiceMath::Roots`. See [docs/perl.md](https://github.com/ricemath/ricemath-roots/blob/main/docs/perl.md) for the Perl install steps.

Run this command in your project:

```sh
cargo add ricemath-roots
```

Or add this line to the `[dependencies]` section of your `Cargo.toml`:

```toml
ricemath-roots = "0.1"
```

- Current version: 0.2.0 (in preparation; the latest release on crates.io is 0.1.2).
- Rust version: 1.85 or newer (edition 2024).
- Platforms: the crate has no platform code. The release tests run on Linux (x86-64, aarch64, riscv64 and big-endian s390x), macOS (Apple arm64) and Windows (x86-64, MSVC). The crate also builds for `thumbv7em-none-eabihf` and `wasm32-unknown-unknown`. See the [platform notes](https://github.com/ricemath/ricemath-roots/blob/main/docs/platforms.md).
- For `no_std`, add `default-features = false` to the dependency entry.
- For the optional SIMD code of the batch functions, use `cargo add ricemath-roots --features simd`.

- [Worked examples](https://github.com/ricemath/ricemath-roots/blob/main/docs/pages/examples.md)

The import line for the first example is `use ricemath_roots::{Options, brent};`.

## Quick start

This program finds the positive zero of `x² - 2` with Brent's method.
Here, `x` and `f(x)` have no unit.
The `?` operator returns a solver error to the caller.

```rust
use ricemath_roots::{Error, Options, brent};

fn main() -> Result<(), Error<f64>> {
    let options = Options::<f64>::default();
    let root = brent(|x: f64| x * x - 2.0, 0.0, 2.0, &options)?;
    println!("root = {:.9}", root.root);
    println!("f(root) = {:e}", root.value);
    println!("stop = {:?}", root.stop);
    println!(
        "iterations = {}, calls of f = {}",
        root.iterations, root.evaluations
    );
    Ok(())
}
```

Printed result:

```text
root = 1.414213562
f(root) = 1.7674750552032492e-13
stop = Tolerance
iterations = 16, calls of f = 18
```

This program shows an error.
The function `x² + 1` is never zero, so the interval has no sign change.
The solver gives `NoSignChange`.

```rust
use ricemath_roots::{Error, Options, brent};

fn main() {
    let options = Options::<f64>::default();
    // f(x) = x * x + 1 is positive everywhere:
    // the interval has no sign change.
    match brent(|x: f64| x * x + 1.0, 0.0, 2.0, &options) {
        Ok(root) => println!("root = {}", root.root),
        Err(Error::NoSignChange { f_lo, f_hi, .. }) => {
            println!("no sign change: f(a) = {f_lo}, f(b) = {f_hi}");
        }
        Err(other) => println!("other error: {other:?}"),
    }
}
```

Printed result:

```text
no sign change: f(a) = 1, f(b) = 5
```

## Functions

The table lists every public function of the crate, with a link to its section.
The first nine are free functions that [src/lib.rs](https://github.com/ricemath/ricemath-roots/blob/main/src/lib.rs) exports.
The others are methods of `Options`, the batch functions, and one function for derivatives of roots.

| Function | What it does |
|---|---|
| [`bisect`](#bisect) | Cut the interval in half again and again. |
| [`brent`](#brent) | Interpolation with bisection. A good first choice. |
| [`toms748`](#toms748) | Bracketed interpolation. Few calls of `f`. |
| [`chandrupatla`](#chandrupatla) | Hybrid quadratic interpolation and bisection. |
| [`itp`](#itp) | Interpolate, truncate, project. A firm limit on the steps. |
| [`ridders`](#ridders) | Exponential interpolation inside the bracket. |
| [`newton`](#newton) | Follows the tangent line. Needs `f` and `f'`. |
| [`halley`](#halley) | Uses the first and second derivatives. |
| [`expand_bracket`](#expand_bracket) | Widens a start interval until it has a sign change. |
| [`Options::default`](#optionsdefault) | The standard settings. |
| [`Options::tolerance`](#optionstolerance) | The allowed width at a point. |
| [`Options::converged`](#optionsconverged) | Tests if an interval is narrow enough. |
| [`Options::validate`](#optionsvalidate) | Checks the settings. |
| [`bisect_batch`](#bisect_batch) | Bisection on many intervals in one call. |
| [`chandrupatla_batch`](#chandrupatla_batch) | Chandrupatla on many intervals in one call. |
| [`batch_kernel`](#batch_kernel) | Names the code path of the batch functions. |
| [`attach_derivative`](#attach_derivative) | The derivative of a root with respect to a parameter. |

Rules for all sections:

- U is the unit of `x`. V is the unit of `f(x)`. The crate assigns no physical units.
- Root estimates and interval ends have unit U. Function values have unit V.
- `xtol` has unit U. `rtol` has no unit. `max_iter` is a count.
- `T` is `f32` or `f64`. Each section covers both.
- Each example is the body of a function that returns `Result`. It uses `f64`. It prints the result that is shown below it.
- The how-to guides show more use cases. They are in the [guide index](https://github.com/ricemath/ricemath-roots/blob/main/docs/guide/index.md).
  - [Find a root without derivatives](https://github.com/ricemath/ricemath-roots/blob/main/docs/guide/find-root-without-derivatives.md): bisection, Brent, TOMS 748, Chandrupatla, ITP and Ridders.
  - [Find a root with derivatives](https://github.com/ricemath/ricemath-roots/blob/main/docs/guide/find-root-with-derivatives.md): Newton with a first derivative, and Halley with first and second derivatives.
  - [Expand an interval to bracket a root](https://github.com/ricemath/ricemath-roots/blob/main/docs/guide/expand-interval-to-bracket-root.md): find a sign change before you solve.
  - [Numbers with an uncertainty](https://github.com/ricemath/ricemath-roots/blob/main/docs/guide/numbers-with-an-uncertainty.md): this library has no call that takes an uncertainty.

Give finite bracket ends in either order.
The signs at the ends must be opposite, or one end must be a zero.
The function must be continuous on the bracket. The crate does not find a pole or a flat zone.
A solver finds one root. It does not find all roots.
Newton and Halley also need a finite `x0` in the closed bracket.
A zero or non-finite derivative causes a bisection step. A non-finite function value is an error.

### `bisect`

- **In plain words:** Finds a root by cutting the interval in half again and again. Use it when you want the simplest and most certain method. It is slow, but it always works on a valid bracket.

- **Call:** The Rust signature is:

```rust,ignore
pub fn bisect<T: Float, F: FnMut(T) -> T>(
    f: F,
    a: T,
    b: T,
    options: &Options<T>,
) -> Result<Root<T>, Error<T>>
```

- **Inputs:**

  - `f`: closure; unit U. Your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
  - `a`: `T`; unit U. The two ends of the interval (unit U). Both are finite. You can give them in any order.
  - `b`: `T`; unit U. The two ends of the interval (unit U). Both are finite. You can give them in any order.
  - `options`: `&Options<T>`; unit count. The settings (see `Options::default`). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

- **Result:**

The type is `Result<Root<T>, Error<T>>`. The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped.

- `root`: `T`; unit U. The estimate of the root.
- `value`: `T`; unit V. `f(root)`.
- `bracket`: `(T, T)`; unit U. The final interval. It holds the root.
- `iterations`: `u32`; unit count. The number of rounds.
- `evaluations`: `u32`; unit count. The number of calls of `f`. A call that gives derivatives is one call.
- `stop`: `Stop`; unit none. `ExactZero`: a function value is exactly zero. `Tolerance`: the interval meets the tolerance rule. `NoProgress`: the ends are neighbouring floats.

- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput { reason }` | An end is not finite, or an option is not valid. | Give finite ends. Give `xtol` and `rtol` that are finite and at least 0, and `max_iter` of 1 or more. |
| `NoSignChange { lo, hi, f_lo, f_hi }` | `f(a)` and `f(b)` have the same sign and neither is 0. | Give an interval that holds a sign change. Use `expand_bracket` to find one. |
| `NonFiniteValue { x, value }` | `f` returned NaN or infinity at `x`. | Make `f` return a finite number on the whole interval. |
| `IterationLimit { best, bracket, iterations, evaluations }` | The search used all `max_iter` iterations before it met the tolerance. | Raise `max_iter`, `xtol` or `rtol`. The error holds the best estimate so far. |

- **Example:**

```rust
use ricemath_roots::{Options, bisect};

let options = Options::<f64>::default();
let root = bisect(|x: f64| x * x - 2.0, 0.0, 2.0, &options)?;
println!("root = {:.9}", root.root);
println!("stop = {:?}", root.stop);
println!("calls of f = {}", root.evaluations);

Ok::<(), ricemath_roots::Error<f64>>(())
```

Printed result:

```text
root = 1.414213562
stop = Tolerance
calls of f = 42
```

- **Method:** Bisection: it halves the interval and keeps the half with the sign change.

### `brent`

- **In plain words:** Finds a root in an interval quickly and safely. Use it as your first choice when you have a bracket and no derivative.

- **Call:** The Rust signature is:

```rust,ignore
pub fn brent<T: Float, F: FnMut(T) -> T>(
    f: F,
    a: T,
    b: T,
    options: &Options<T>,
) -> Result<Root<T>, Error<T>>
```

- **Inputs:**

  - `f`: closure; unit U. Your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
  - `a`: `T`; unit U. The two ends of the interval (unit U). Both are finite. You can give them in any order.
  - `b`: `T`; unit U. The two ends of the interval (unit U). Both are finite. You can give them in any order.
  - `options`: `&Options<T>`; unit count. The settings (see `Options::default`). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

- **Result:**

The type is `Result<Root<T>, Error<T>>`. The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped. The fields are the same as for `bisect`.

- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput { reason }` | An end is not finite, or an option is not valid. | Give finite ends. Give `xtol` and `rtol` that are finite and at least 0, and `max_iter` of 1 or more. |
| `NoSignChange { lo, hi, f_lo, f_hi }` | `f(a)` and `f(b)` have the same sign and neither is 0. | Give an interval that holds a sign change. Use `expand_bracket` to find one. |
| `NonFiniteValue { x, value }` | `f` returned NaN or infinity at `x`. | Make `f` return a finite number on the whole interval. |
| `IterationLimit { best, bracket, iterations, evaluations }` | The search used all `max_iter` iterations before it met the tolerance. | Raise `max_iter`, `xtol` or `rtol`. The error holds the best estimate so far. |

- **Example:**

```rust
use ricemath_roots::{Options, brent};

let options = Options::<f64>::default();
let root = brent(|x: f64| x * x - 2.0, 0.0, 2.0, &options)?;
println!("root = {:.9}", root.root);
println!("stop = {:?}", root.stop);
println!("calls of f = {}", root.evaluations);

Ok::<(), ricemath_roots::Error<f64>>(())
```

Printed result:

```text
root = 1.414213562
stop = Tolerance
calls of f = 18
```

- **Method:** Brent's method: it uses interpolation and falls back to halving when the interpolation is poor.

### `toms748`

- **In plain words:** Finds a root in an interval with few calls of your function. Use it when each call is slow or costly.

- **Call:** The Rust signature is:

```rust,ignore
pub fn toms748<T: Float, F: FnMut(T) -> T>(
    f: F,
    a: T,
    b: T,
    options: &Options<T>,
) -> Result<Root<T>, Error<T>>
```

- **Inputs:**

  - `f`: closure; unit U. Your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
  - `a`: `T`; unit U. The two ends of the interval (unit U). Both are finite. You can give them in any order.
  - `b`: `T`; unit U. The two ends of the interval (unit U). Both are finite. You can give them in any order.
  - `options`: `&Options<T>`; unit count. The settings (see `Options::default`). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

- **Result:**

The type is `Result<Root<T>, Error<T>>`. The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped. The fields are the same as for `bisect`.

- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput { reason }` | An end is not finite, or an option is not valid. | Give finite ends. Give `xtol` and `rtol` that are finite and at least 0, and `max_iter` of 1 or more. |
| `NoSignChange { lo, hi, f_lo, f_hi }` | `f(a)` and `f(b)` have the same sign and neither is 0. | Give an interval that holds a sign change. Use `expand_bracket` to find one. |
| `NonFiniteValue { x, value }` | `f` returned NaN or infinity at `x`. | Make `f` return a finite number on the whole interval. |
| `IterationLimit { best, bracket, iterations, evaluations }` | The search used all `max_iter` iterations before it met the tolerance. | Raise `max_iter`, `xtol` or `rtol`. The error holds the best estimate so far. |

- **Example:**

```rust
use ricemath_roots::{Options, toms748};

let options = Options::<f64>::default();
let root = toms748(|x: f64| x * x - 2.0, 0.0, 2.0, &options)?;
println!("root = {:.9}", root.root);
println!("stop = {:?}", root.stop);
println!("calls of f = {}", root.evaluations);

Ok::<(), ricemath_roots::Error<f64>>(())
```

Printed result:

```text
root = 1.414213562
stop = Tolerance
calls of f = 11
```

- **Method:** TOMS 748: it uses higher-order interpolation inside the bracket and keeps the bracket valid.

### `chandrupatla`

- **In plain words:** Finds a root in an interval with a good mix of speed and safety. Use it when you want a method that is quick on smooth functions and still safe on hard ones.

- **Call:** The Rust signature is:

```rust,ignore
pub fn chandrupatla<T: Float, F: FnMut(T) -> T>(
    f: F,
    a: T,
    b: T,
    options: &Options<T>,
) -> Result<Root<T>, Error<T>>
```

- **Inputs:**

  - `f`: closure; unit U. Your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
  - `a`: `T`; unit U. The two ends of the interval (unit U). Both are finite. You can give them in any order.
  - `b`: `T`; unit U. The two ends of the interval (unit U). Both are finite. You can give them in any order.
  - `options`: `&Options<T>`; unit count. The settings (see `Options::default`). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

- **Result:**

The type is `Result<Root<T>, Error<T>>`. The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped. The fields are the same as for `bisect`.

- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput { reason }` | An end is not finite, or an option is not valid. | Give finite ends. Give `xtol` and `rtol` that are finite and at least 0, and `max_iter` of 1 or more. |
| `NoSignChange { lo, hi, f_lo, f_hi }` | `f(a)` and `f(b)` have the same sign and neither is 0. | Give an interval that holds a sign change. Use `expand_bracket` to find one. |
| `NonFiniteValue { x, value }` | `f` returned NaN or infinity at `x`. | Make `f` return a finite number on the whole interval. |
| `IterationLimit { best, bracket, iterations, evaluations }` | The search used all `max_iter` iterations before it met the tolerance. | Raise `max_iter`, `xtol` or `rtol`. The error holds the best estimate so far. |

- **Example:**

```rust
use ricemath_roots::{Options, chandrupatla};

let options = Options::<f64>::default();
let root = chandrupatla(|x: f64| x * x - 2.0, 0.0, 2.0, &options)?;
println!("root = {:.9}", root.root);
println!("stop = {:?}", root.stop);
println!("calls of f = {}", root.evaluations);

Ok::<(), ricemath_roots::Error<f64>>(())
```

Printed result:

```text
root = 1.414213562
stop = Tolerance
calls of f = 9
```

- **Method:** Chandrupatla's method: it uses quadratic interpolation and falls back to halving.

### `itp`

- **In plain words:** Finds a root in an interval and bounds the work that it needs. Use it when you want a fast method with a firm limit on the number of steps.

- **Call:** The Rust signature is:

```rust,ignore
pub fn itp<T: Float, F: FnMut(T) -> T>(
    f: F,
    a: T,
    b: T,
    options: &Options<T>,
) -> Result<Root<T>, Error<T>>
```

- **Inputs:**

  - `f`: closure; unit U. Your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
  - `a`: `T`; unit U. The two ends of the interval (unit U). Both are finite. You can give them in any order.
  - `b`: `T`; unit U. The two ends of the interval (unit U). Both are finite. You can give them in any order.
  - `options`: `&Options<T>`; unit count. The settings (see `Options::default`). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

- **Result:**

The type is `Result<Root<T>, Error<T>>`. The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped. The fields are the same as for `bisect`.

- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput { reason }` | An end is not finite, or an option is not valid. | Give finite ends. Give `xtol` and `rtol` that are finite and at least 0, and `max_iter` of 1 or more. |
| `NoSignChange { lo, hi, f_lo, f_hi }` | `f(a)` and `f(b)` have the same sign and neither is 0. | Give an interval that holds a sign change. Use `expand_bracket` to find one. |
| `NonFiniteValue { x, value }` | `f` returned NaN or infinity at `x`. | Make `f` return a finite number on the whole interval. |
| `IterationLimit { best, bracket, iterations, evaluations }` | The search used all `max_iter` iterations before it met the tolerance. | Raise `max_iter`, `xtol` or `rtol`. The error holds the best estimate so far. |

- **Example:**

```rust
use ricemath_roots::{Options, itp};

let options = Options::<f64>::default();
let root = itp(|x: f64| x * x - 2.0, 0.0, 2.0, &options)?;
println!("root = {:.9}", root.root);
println!("stop = {:?}", root.stop);
println!("calls of f = {}", root.evaluations);

Ok::<(), ricemath_roots::Error<f64>>(())
```

Printed result:

```text
root = 1.414213562
stop = Tolerance
calls of f = 11
```

- **Method:** ITP (interpolate, truncate, project): it interpolates, then moves the guess toward the middle of the interval.

### `ridders`

- **In plain words:** Finds a root in an interval with a smooth, steady search. Use it when the function is smooth and you want a simple method that is faster than halving.

- **Call:** The Rust signature is:

```rust,ignore
pub fn ridders<T: Float, F: FnMut(T) -> T>(
    f: F,
    a: T,
    b: T,
    options: &Options<T>,
) -> Result<Root<T>, Error<T>>
```

- **Inputs:**

  - `f`: closure; unit U. Your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
  - `a`: `T`; unit U. The two ends of the interval (unit U). Both are finite. You can give them in any order.
  - `b`: `T`; unit U. The two ends of the interval (unit U). Both are finite. You can give them in any order.
  - `options`: `&Options<T>`; unit count. The settings (see `Options::default`). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

- **Result:**

The type is `Result<Root<T>, Error<T>>`. The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped. The fields are the same as for `bisect`.

- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput { reason }` | An end is not finite, or an option is not valid. | Give finite ends. Give `xtol` and `rtol` that are finite and at least 0, and `max_iter` of 1 or more. |
| `NoSignChange { lo, hi, f_lo, f_hi }` | `f(a)` and `f(b)` have the same sign and neither is 0. | Give an interval that holds a sign change. Use `expand_bracket` to find one. |
| `NonFiniteValue { x, value }` | `f` returned NaN or infinity at `x`. | Make `f` return a finite number on the whole interval. |
| `IterationLimit { best, bracket, iterations, evaluations }` | The search used all `max_iter` iterations before it met the tolerance. | Raise `max_iter`, `xtol` or `rtol`. The error holds the best estimate so far. |

- **Example:**

```rust
use ricemath_roots::{Options, ridders};

let options = Options::<f64>::default();
let root = ridders(|x: f64| x * x - 2.0, 0.0, 2.0, &options)?;
println!("root = {:.9}", root.root);
println!("stop = {:?}", root.stop);
println!("calls of f = {}", root.evaluations);

Ok::<(), ricemath_roots::Error<f64>>(())
```

Printed result:

```text
root = 1.414213562
stop = Tolerance
calls of f = 14
```

- **Method:** Ridders' method: it uses exponential interpolation and keeps a bracket as a safeguard.

### `newton`

- **In plain words:** Finds a root when you can also give the slope of the function. Use it when the slope is easy to write and you have a good first guess.

- **Call:** The Rust signature is:

```rust,ignore
pub fn newton<T: Float, F: FnMut(T) -> (T, T)>(
    f: F,
    a: T,
    b: T,
    x0: T,
    options: &Options<T>,
) -> Result<Root<T>, Error<T>>
```

- **Inputs:**

  - `f`: closure; unit U. Your function. It takes `x` (unit U) and returns the pair `(f(x), f'(x))`; the slope `f'(x)` has unit V per U. It must return a finite function value.
  - `a`: `T`; unit U. The two ends of the interval (unit U). Both are finite. `f` must change sign between them.
  - `b`: `T`; unit U. The two ends of the interval (unit U). Both are finite. `f` must change sign between them.
  - `x0`: `T`; unit U. The first guess (unit U). It is finite and inside the closed interval.
  - `options`: `&Options<T>`; unit count. The settings (see `Options::default`). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

- **Result:**

The type is `Result<Root<T>, Error<T>>`. The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped. The fields are the same as for `bisect`.

- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput { reason }` | An end or `x0` is not finite, `x0` is outside the interval, or an option is not valid. | Give finite ends and an `x0` inside the closed interval. Check the options. |
| `NoSignChange { lo, hi, f_lo, f_hi }` | `f(a)` and `f(b)` have the same sign and neither is 0. | Give an interval that holds a sign change. Use `expand_bracket` to find one. |
| `NonFiniteValue { x, value }` | `f` returned NaN or infinity at `x`. | Make `f` return a finite number on the whole interval. |
| `IterationLimit { best, bracket, iterations, evaluations }` | The search used all `max_iter` iterations before it met the tolerance. | Raise `max_iter`, `xtol` or `rtol`. The error holds the best estimate so far. |

- **Example:**

```rust
use ricemath_roots::{Options, newton};

let options = Options::<f64>::default();
let f = |x: f64| (x * x - 2.0, 2.0 * x);
let root = newton(f, 0.0, 2.0, 1.0, &options)?;
println!("root = {:.9}", root.root);
println!("stop = {:?}", root.stop);
println!("calls of f = {}", root.evaluations);

Ok::<(), ricemath_roots::Error<f64>>(())
```

Printed result:

```text
root = 1.414213562
stop = Tolerance
calls of f = 38
```

- **Method:** Newton's method: it follows the tangent line, and it uses bisection when a step is refused.

### `halley`

- **In plain words:** Finds a root when you can give the slope and the slope of the slope. Use it when both are easy to write and you want fewer steps.

- **Call:** The Rust signature is:

```rust,ignore
pub fn halley<T: Float, F: FnMut(T) -> (T, T, T)>(
    f: F,
    a: T,
    b: T,
    x0: T,
    options: &Options<T>,
) -> Result<Root<T>, Error<T>>
```

- **Inputs:**

  - `f`: closure; unit U. Your function. It takes `x` (unit U) and returns the triple `(f(x), f'(x), f''(x))`; the second derivative has unit V per U squared. It must return a finite function value.
  - `a`: `T`; unit U. The two ends of the interval (unit U). Both are finite. `f` must change sign between them.
  - `b`: `T`; unit U. The two ends of the interval (unit U). Both are finite. `f` must change sign between them.
  - `x0`: `T`; unit U. The first guess (unit U). It is finite and inside the closed interval.
  - `options`: `&Options<T>`; unit count. The settings (see `Options::default`). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

- **Result:**

The type is `Result<Root<T>, Error<T>>`. The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped. The fields are the same as for `bisect`.

- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput { reason }` | An end or `x0` is not finite, `x0` is outside the interval, or an option is not valid. | Give finite ends and an `x0` inside the closed interval. Check the options. |
| `NoSignChange { lo, hi, f_lo, f_hi }` | `f(a)` and `f(b)` have the same sign and neither is 0. | Give an interval that holds a sign change. Use `expand_bracket` to find one. |
| `NonFiniteValue { x, value }` | `f` returned NaN or infinity at `x`. | Make `f` return a finite number on the whole interval. |
| `IterationLimit { best, bracket, iterations, evaluations }` | The search used all `max_iter` iterations before it met the tolerance. | Raise `max_iter`, `xtol` or `rtol`. The error holds the best estimate so far. |

- **Example:**

```rust
use ricemath_roots::{Options, halley};

let options = Options::<f64>::default();
let f = |x: f64| (x * x - 2.0, 2.0 * x, 2.0);
let root = halley(f, 0.0, 2.0, 1.0, &options)?;
println!("root = {:.9}", root.root);
println!("stop = {:?}", root.stop);
println!("calls of f = {}", root.evaluations);

Ok::<(), ricemath_roots::Error<f64>>(())
```

Printed result:

```text
root = 1.414213562
stop = Tolerance
calls of f = 10
```

- **Method:** Halley's method: it uses the first and second derivatives for each step, and it uses bisection when a step is refused.

### `expand_bracket`

- **In plain words:** Looks for an interval with a sign change when you only know a place to start. It makes the interval wider again and again, around the same centre. Use it before `brent` or `bisect`.

- **Call:** The Rust signature is:

```rust,ignore
pub fn expand_bracket<T: Float, F: FnMut(T) -> T>(
    f: F,
    a: T,
    b: T,
    factor: T,
    max_steps: u32,
) -> Result<Bracket<T>, Error<T>>
```

- **Inputs:**

  - `f`: closure; unit U. Your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
  - `a`: `T`; unit U. The start interval (unit U). Both are finite. You can give them in any order.
  - `b`: `T`; unit U. The start interval (unit U). Both are finite. You can give them in any order.
  - `factor`: `T`; unit dimensionless. How much the width grows at each step. It is dimensionless, finite and greater than 1. A value of 2 doubles the width.
  - `max_steps`: `u32`; unit count. The largest number of widening steps. It is a count. It can be 0, and then the function only checks the start interval.

- **Result:**

The type is `Result<Bracket<T>, Error<T>>`. The ends `lo` and `hi` (unit U), the values `f_lo` and `f_hi` (unit V), and the number of calls of `f`. Give `lo` and `hi` to a solver.

- `lo`, `hi`: `T`; unit U. The ends of the new interval.
- `f_lo`, `f_hi`: `T`; unit V. `f(lo)` and `f(hi)`.
- `evaluations`: `u32`; unit count. The number of calls of `f`.

- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput { reason }` | `factor` is not finite or not greater than 1, an end is not finite, or a widened end overflows. | Give a finite `factor` above 1 and finite ends. |
| `NoSignChange { lo, hi, f_lo, f_hi }` | No zero and no sign change appear within `max_steps`. | Raise `max_steps` or `factor`, or choose another start. |
| `NonFiniteValue { x, value }` | `f` returned NaN or infinity at `x`. | Make `f` return a finite number on the whole interval. |

- **Example:**

```rust
use ricemath_roots::expand_bracket;

let found = expand_bracket(
    |x: f64| x * x * x - 10.0,
    0.0,
    1.0,
    2.0,
    20,
)?;
println!("lo = {}, hi = {}", found.lo, found.hi);
println!("f(lo) = {}, f(hi) = {}", found.f_lo, found.f_hi);
println!("calls of f = {}", found.evaluations);

Ok::<(), ricemath_roots::Error<f64>>(())
```

Printed result:

```text
lo = -1.5, hi = 2.5
f(lo) = -13.375, f(hi) = 5.625
calls of f = 6
```

- **Method:** Widening about a fixed centre: each step multiplies the width by `factor`, and it needs two calls of `f`.

### `Options::default`

- **In plain words:** Gives you the standard settings. Use it when you have no special need. You can change one field after that.

- **Call:** The Rust signature is:

```rust,ignore
impl<T: Float> Default for Options<T> {
    fn default() -> Self
}
```

- **Inputs:**

This function takes no input.

- **Result:**

An `Options` value with `xtol` = 2e-12 (unit U), `rtol` = 4 times the machine epsilon of the number type (dimensionless) and `max_iter` = 100.

- **Errors:**

None. This function does not fail.

- **Example:**

```rust
use ricemath_roots::Options;

let options = Options::<f64>::default();
println!("xtol = {:e}", options.xtol);
println!("rtol = {:e}", options.rtol);
println!("max_iter = {}", options.max_iter);

Ok::<(), ricemath_roots::Error<f64>>(())
```

Printed result:

```text
xtol = 2e-12
rtol = 8.881784197001252e-16
max_iter = 100
```

- **Method:** It returns fixed values.

### `Options::tolerance`

- **In plain words:** Tells you how narrow the final interval must be at a given point. Use it when you want to compare an answer with the tolerance.

- **Call:** This is a method of `Options<T>`. The Rust signature is:

```rust,ignore
pub fn tolerance(&self, x: T) -> T
```

- **Inputs:**

  - `x`: `T`; unit U. The estimate (unit U). It is finite.

- **Result:**

The allowed width (unit U): `xtol` plus `rtol` times the absolute value of `x`.

- **Errors:**

None. This function does not fail. A very large number can overflow.

- **Example:**

```rust
use ricemath_roots::Options;

let options = Options::<f64>::default();
println!("width at x = 1000: {:e}", options.tolerance(1000.0));

Ok::<(), ricemath_roots::Error<f64>>(())
```

Printed result:

```text
width at x = 1000: 2.888178419700125e-12
```

- **Method:** One sum and one product.

### `Options::converged`

- **In plain words:** Tells you if an interval is narrow enough. Use it when you want to test a bracket by yourself.

- **Call:** This is a method of `Options<T>`. The Rust signature is:

```rust,ignore
pub fn converged(&self, a: T, b: T, x: T) -> bool
```

- **Inputs:**

  - `a`: `T`; unit U. The ends of the interval (unit U). Both are finite. You can give them in any order.
  - `b`: `T`; unit U. The ends of the interval (unit U). Both are finite. You can give them in any order.
  - `x`: `T`; unit U. The estimate (unit U). It is finite.

- **Result:**

`true` when the width of the interval is at most the tolerance at `x`; otherwise `false`.

- **Errors:**

None. This function does not fail. A very large number can overflow.

- **Example:**

```rust
use ricemath_roots::Options;

let options = Options::<f64>::default();
println!("{}", options.converged(1.0, 1.0 + 1e-13, 1.0));
println!("{}", options.converged(1.0, 1.001, 1.0));

Ok::<(), ricemath_roots::Error<f64>>(())
```

Printed result:

```text
true
false
```

- **Method:** It compares the width with `Options::tolerance`.

### `Options::validate`

- **In plain words:** Checks that your settings make sense. Use it after you change a field.

- **Call:** This is a method of `Options<T>`. The Rust signature is:

```rust,ignore
pub fn validate(&self) -> Result<(), Error<T>>
```

- **Inputs:**

The settings: `xtol` and `rtol` are finite and at least 0, and `max_iter` is at least 1.

- **Result:**

Nothing, when the settings are valid.

- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput { reason }` | `xtol` or `rtol` is negative, NaN or infinite, or `max_iter` is 0. The error names the first wrong field. | Change that field. |

- **Example:**

```rust
use ricemath_roots::Options;

let mut options = Options::<f64>::default();
options.xtol = -1.0;
println!("{:?}", options.validate());

Ok::<(), ricemath_roots::Error<f64>>(())
```

Printed result:

```text
Err(InvalidInput { reason: "xtol must be finite and at least 0" })
```

- **Method:** It tests each field.

### `bisect_batch`

- **In plain words:** Solves many intervals with bisection in one call. Use it when you have many similar problems.

- **Call:** The path is `ricemath_roots::batch::bisect_batch`. The Rust signature is:

```rust,ignore
pub fn bisect_batch<T: BatchFloat, F: FnMut(usize, &[T], &mut [T])>(
    f: F,
    a: &[T],
    b: &[T],
    options: &Options<T>,
    out: &mut [Result<Root<T>, Error<T>>],
) -> Result<(), BatchError>
```

- **Inputs:**

  - `f`: closure; unit U. Your function for a group of points. It takes `first` (the index of the first point), the list of points `xs` (unit U) and a list `values` (unit V) that it must fill. `xs` holds at most 64 points. A point of a finished interval can be 0; ignore its value.
  - `a`: `T`; unit U. Lists of the interval ends (unit U). Both have the same length as `out`.
  - `b`: `T`; unit U. Lists of the interval ends (unit U). Both have the same length as `out`.
  - `options`: `&Options<T>`; unit count. The settings (see `Options::default`). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.
  - `out`: `&mut [Result<Root<T>, Error<T>>]`; unit none. A list of results, one for each interval. The function writes into it.

- **Result:**

Nothing, when the call runs. Each place of `out` holds the result of one interval, the same as the single function gives.

- **Errors:**

- The call returns `BatchError::LengthMismatch { a, b, out }` when `a`, `b` and `out` have different lengths. Give three lists of the same length. The function `f` is not called.
- An interval can fail with the errors of `bisect`. The error goes into its place in `out`. Correct that interval as the table of that function says.

- **Example:**

```rust
use ricemath_roots::batch::bisect_batch;
use ricemath_roots::{Error, Options, Root};

let a = [0.0, 0.0, 2.0];
let b = [2.0, 3.0, 3.0];
let options = Options::<f64>::default();
let mut out: [Result<Root<f64>, Error<f64>>; 3] =
    core::array::from_fn(|_| {
        Err(Error::InvalidInput { reason: "not set" })
    });
let f = |_first: usize, xs: &[f64], values: &mut [f64]| {
    for (value, x) in values.iter_mut().zip(xs) {
        *value = x * x - 2.0;
    }
};
bisect_batch(f, &a, &b, &options, &mut out)
    .expect("the lists have the same length");
for result in &out {
    match result {
        Ok(root) => println!("root = {:.9}", root.root),
        Err(error) => println!("error: {error:?}"),
    }
}

Ok::<(), Error<f64>>(())
```

Printed result:

```text
root = 1.414213562
root = 1.414213562
error: NoSignChange { lo: 2.0, hi: 3.0, f_lo: 2.0, f_hi: 7.0 }
```

- **Method:** Bisection on each interval.

### `chandrupatla_batch`

- **In plain words:** Solves many intervals with Chandrupatla's method in one call. Use it when you have many similar problems and the functions are smooth.

- **Call:** The path is `ricemath_roots::batch::chandrupatla_batch`. The Rust signature is:

```rust,ignore
pub fn chandrupatla_batch<
    T: BatchFloat,
    F: FnMut(usize, &[T], &mut [T]),
>(
    f: F,
    a: &[T],
    b: &[T],
    options: &Options<T>,
    out: &mut [Result<Root<T>, Error<T>>],
) -> Result<(), BatchError>
```

- **Inputs:**

  - `f`: closure; unit U. Your function for a group of points. It takes `first` (the index of the first point), the list of points `xs` (unit U) and a list `values` (unit V) that it must fill. `xs` holds at most 64 points. A point of a finished interval can be 0; ignore its value.
  - `a`: `T`; unit U. Lists of the interval ends (unit U). Both have the same length as `out`.
  - `b`: `T`; unit U. Lists of the interval ends (unit U). Both have the same length as `out`.
  - `options`: `&Options<T>`; unit count. The settings (see `Options::default`). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.
  - `out`: `&mut [Result<Root<T>, Error<T>>]`; unit none. A list of results, one for each interval. The function writes into it.

- **Result:**

Nothing, when the call runs. Each place of `out` holds the result of one interval, the same as the single function gives.

- **Errors:**

- The call returns `BatchError::LengthMismatch { a, b, out }` when `a`, `b` and `out` have different lengths. Give three lists of the same length. The function `f` is not called.
- An interval can fail with the errors of `chandrupatla`. The error goes into its place in `out`. Correct that interval as the table of that function says.

- **Example:**

```rust
use ricemath_roots::batch::chandrupatla_batch;
use ricemath_roots::{Error, Options, Root};

let a = [0.0, 0.0, 2.0];
let b = [2.0, 3.0, 3.0];
let options = Options::<f64>::default();
let mut out: [Result<Root<f64>, Error<f64>>; 3] =
    core::array::from_fn(|_| {
        Err(Error::InvalidInput { reason: "not set" })
    });
let f = |_first: usize, xs: &[f64], values: &mut [f64]| {
    for (value, x) in values.iter_mut().zip(xs) {
        *value = x * x - 2.0;
    }
};
chandrupatla_batch(f, &a, &b, &options, &mut out)
    .expect("the lists have the same length");
for result in &out {
    match result {
        Ok(root) => println!("root = {:.9}", root.root),
        Err(error) => println!("error: {error:?}"),
    }
}

Ok::<(), Error<f64>>(())
```

Printed result:

```text
root = 1.414213562
root = 1.414213562
error: NoSignChange { lo: 2.0, hi: 3.0, f_lo: 2.0, f_hi: 7.0 }
```

- **Method:** Chandrupatla's method on each interval.

### `batch_kernel`

- **In plain words:** Tells you which code the batch functions use on your computer. Use it when you want to know if a faster code path is on.

- **Call:** The path is `ricemath_roots::batch::batch_kernel`. The Rust signature is:

```rust,ignore
pub fn batch_kernel() -> &'static str
```

- **Inputs:**

This function takes no input.

- **Result:**

A name: `scalar`, `x86-64-v3 avx2` or `aarch64 neon`.

- **Errors:**

None. This function does not fail.

- **Example:**

```rust
use ricemath_roots::batch::batch_kernel;

let known = ["scalar", "x86-64-v3 avx2", "aarch64 neon"];
println!("known kernel: {}", known.contains(&batch_kernel()));

Ok::<(), ricemath_roots::Error<f64>>(())
```

Printed result:

```text
known kernel: true
```

- **Method:** It reads the code path that was selected.

### `attach_derivative`

- **In plain words:** Tells you how a root moves when a parameter moves. Use it after you solve a problem with plain numbers.

- **Call:** The path is `ricemath_roots::implicit::attach_derivative`. The Rust signature is:

```rust,ignore
pub fn attach_derivative<T: Float, const N: usize>(
    root: T,
    residual: Dual<T, N>,
    slope: T,
) -> Option<Dual<T, N>>
```

- **Inputs:**

  - `root`: `T`; unit U. The root that you found (unit U). It is finite.
  - `residual`: `Dual<T, N>`; unit V. The value of `f(root, p)` that you calculate with the root as a constant and the parameters as dual numbers (unit V). Limits: none.
  - `slope`: `T`; unit V per U. The slope `df/dx` at the root (unit V per U). It is finite and not 0.

- **Result:**

A dual number with the value of `root` and the derivatives of the root with respect to the parameters. Each one is minus the residual part divided by the slope.

- **Errors:**

- The function returns `None` when `root`, the value of `residual`, or `slope` is not finite, or when `slope` is 0. Give finite numbers and a slope that is not 0. A multiple root has slope 0.
- It does not check that the residual is small. You must do that.

- **Example:**

```rust
use ricemath_roots::implicit::{Dual, attach_derivative};

// The root of x * x - p = 0 for p = 4 is x = 2. The slope is 2 * x = 4.
let p = Dual::<f64, 1>::variable(4.0, 0).unwrap();
let residual = Dual::constant(2.0) * Dual::constant(2.0) - p;
let d = attach_derivative(2.0, residual, 4.0).unwrap();
println!("d root / d p = {:?}", d.parts());

Ok::<(), ricemath_roots::Error<f64>>(())
```

Printed result:

```text
d root / d p = [0.25]
```

- **Method:** The implicit function rule.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Errors

A solver gives `Result<Root<T>, Error<T>>`. Expansion gives `Result<Bracket<T>, Error<T>>`.
All functions use the root-level `Error<T>` type:

| Error variant | When it is returned |
|---|---|
| `InvalidInput { reason }` | Invalid options, non-finite bracket ends, or an invalid derivative start. Expansion also refuses a non-finite `factor`, `factor <= 1`, or overflow of expanded ends. |
| `NoSignChange { lo, hi, f_lo, f_hi }` | The ends of a solver have equal nonzero signs, or expansion uses all `max_steps` without a zero or a sign change. |
| `NonFiniteValue { x, value }` | A function evaluation returns NaN or infinity. |
| `IterationLimit { best, bracket, iterations, evaluations }` | A solver uses all `Options.max_iter` iterations before it can stop correctly. |

The batch functions also use `BatchError::LengthMismatch { a, b, out }`.
`attach_derivative` gives `None` instead of an error.

## Number types

`Options::default()` sets `xtol = 2e-12`, `rtol = 4 * EPSILON` of the type, and `max_iter = 100`.
Both tolerances must be finite and not negative. `max_iter` must be 1 or more.
To change a field, change it after you make the default options.
The tolerance rule is `|hi - lo| <= xtol + rtol * |root|`.

- `Stop::ExactZero`: a calculated function value is exactly zero.
- `Stop::Tolerance`: the bracket meets the tolerance rule.
- `Stop::NoProgress`: the bracket ends are neighbouring floats.

The sealed `Float` trait supports `f32` and `f64`.
For `f32`, use `Options::<f32>::default()` and a closure that takes and returns `f32`.
The examples in this page use `f64`.
Transcendental operations go through `libm` through `Float`.

The batch functions solve many brackets in one call.
They take slices and fill slices. The callback calculates up to 64 points at one time.
Slices of different lengths return `BatchError::LengthMismatch`.
The results have the same bits as the scalar solvers.
The default build uses scalar code and forbids unsafe code.
With the opt-in `simd` feature, the crate selects x86-64-v3 AVX2 at run time, or aarch64 NEON, for the `chandrupatla` batch functions. The `bisect` batch functions always use the scalar kernel, because the vector kernel was not faster.
It uses scalar code on other targets, and in `no_std` without the target feature.
`RICEMATH_ROOTS_BATCH_KERNEL=scalar` forces the scalar code.
The [measured batch benchmarks](https://github.com/ricemath/ricemath-roots/blob/main/docs/benchmarks.md) give the timings and tell how to run them again.

The function `name` takes `f64`. The form `name_f32` takes `f32` and rounds one time. The form `name_u` takes measured numbers, and `name_ratio` takes integers and exact ratios. The ratio result is exact when the formula has only `+`, `-`, `*`, `/` and whole powers. A 64-bit integer that `f64` cannot hold is an error: `9_007_199_254_740_993_i64.to_f64()` gives `None`, and `7_u32.to_f64()` gives `Some(7.0)`. `(1, 3).to_f64()` gives `Some(0.3333333333333333)`, rounded one time. The file `docs/number-forms.tsv` has the list of the forms of each function.

## Accuracy

The team compared each solver with other ways to find the same roots.
The [validation report](https://github.com/ricemath/ricemath-roots/blob/main/docs/validation-report.json) lists the checks.
It covers 204 `f64` problems and 193 `f32` problems for each solver that needs no derivative, and for expansion with bisection.
Newton and Halley each use 157 `f64` problems and 147 `f32` problems that have derivatives.

The report has 25 functions with reference data. The other 16 are the polynomial, real-root and system functions. They use the rows of their own reference files, in `f64` only. Functions with no reference rows are not in the report.

- Check 1 compares the root with a 60-digit bisection in the mpmath library.
- Check 2 compares the root with SciPy 1.16.3 `brentq` and `toms748`, on the functions of SciPy.
- Check 3 tests the returned bracket, the function value, the stop rule and the limit on calls.

Every error is inside its allowed tolerance. The [replay helper](https://github.com/ricemath/ricemath-roots/blob/main/tests/common/replay.rs) defines the tolerances.
The largest error is 1.000 of its allowed tolerance. It is for `ridders` in `f32`, in check `P`.
This covers the test problems. It is not a guarantee for all inputs.
The `f32` tests calculate the functions in `f64` and round to `f32`.
They omit 11 problems of the catalog because of rounded poles or overflow.

The table shows the measured calls of your function for each solver, with the number of problems in brackets.
These counts are not timing benchmarks. [docs/validation](https://github.com/ricemath/ricemath-roots/blob/main/docs/validation/README.md) has one page for each solver.

| Solver | `f64` calls (problems) | `f32` calls (problems) |
| --- | ---: | ---: |
| `bisect` | 9492 (204) | 6156 (193) |
| `brent` | 6233 (204) | 4445 (193) |
| `toms748` | 6017 (204) | 4311 (193) |
| `chandrupatla` | 4186 (204) | 3340 (193) |
| `itp` | 5467 (204) | 4128 (193) |
| `ridders` | 5701 (204) | 4251 (193) |
| `newton` | 5515 (157) | 3542 (147) |
| `halley` | 2589 (157) | 2700 (147) |

See also the [release checklist](https://github.com/ricemath/ricemath-roots/blob/main/docs/release-checklist-0.1.md).

## Sources

The methods are classical. Each one has a paper or a book:

- Bisection, Newton and Halley: classical methods. No source text was used.
- Brent (1973), the `brentq` form.
- Alefeld, Potra and Shi (1995), TOMS Algorithm 748.
- Chandrupatla (1997), a hybrid of quadratic interpolation and bisection.
- Oliveira and Takahashi (2020), the ITP method.
- Ridders (1979), exponential interpolation.

The [bibliography](https://github.com/ricemath/ricemath-roots/blob/main/docs/bibliography/README.md) names the source of each function.

The authors wrote the Rust code new from the description of each method.
SciPy 1.16.3 (BSD-3-Clause) gives the test problems and the expected behaviour.
mpmath 1.3.0 (BSD-3-Clause) gives the independent check.
[PROVENANCE.md](https://github.com/ricemath/ricemath-roots/blob/main/PROVENANCE.md) holds the table of sources, the places in each source and what was read.

## Release notes

Newest first. [CHANGELOG.md](https://github.com/ricemath/ricemath-roots/blob/main/CHANGELOG.md) has the full list, with the notes of the other languages.

### 0.1.2 (2026-12-14)

- The SIMD code of the batch functions needs the opt-in `simd` feature. A default build uses plain scalar code and has no unsafe code.

### 0.1.1 (2026-12-08)

- The crate version is now 0.1.1.

### 0.1.0 (2026-12-08)

- First release of the `ricemath-roots` crate on crates.io.
- Root finding in one variable for `f32` and `f64`: bisection, Brent, TOMS 748, Chandrupatla, ITP, Ridders, safeguarded Newton and Halley, and bracket expansion.
- Solvers are free functions that return a typed result or a typed error. You can set the tolerances.
- The library works without the standard library (`no_std`), allocates nothing, and uses `libm` as its only dependency.
- Usage examples, and a validation report with the measured number of calls of your function.

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-roots/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
