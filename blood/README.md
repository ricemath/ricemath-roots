# Blood roots

**Languages:** [Rust](https://github.com/ricemath/ricemath-roots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-roots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-roots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-roots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-roots/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-roots/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-roots/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-roots/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-roots/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-roots/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-roots/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-roots/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-roots/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-roots/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-roots/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-roots/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-roots/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-roots/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-roots/blob/main/blood/README.md)

**This is a pilot.** [Blood](https://github.com/anomalyco/blood) itself is pre-alpha: it changes often and is not for production use. The package is tested with Blood 0.0.25 only. For real work, use one of the other languages.

Find where a function gives zero. Supply your function and an interval with a sign change.
The library returns a root, the function value, an interval and evaluation counts.
It is written in Blood, for `f64` and `f32`. It calls no C code, has no dependency and asks for no access to files, network or other parts of the system.
On the test problems of this library, each result has the same bits as the result of the Rust library.

## Install

Blood has no package registry. Add the package from its Git address, with a full commit of 40 characters.
Run this in the folder of your `package.blood`:

```sh
blood pkg add https://github.com/ricemath/ricemath-roots.git --rev COMMIT --path blood/roots --name ricemath_roots
```

Put the full commit in the place of `COMMIT`. The commit must have the folder `blood/roots`. The command writes the dependency to `package.blood` and the exact version to `package.lock`.
Blood needs Clang 16 or newer to build a program. `blood toolchain use 0.0.25` sets the version of Blood for your project.

## Complete example

Save this program as `main.blood` in a package with the name `example`:

```blood
namespace example

pub fn main() needs { std.sys.Stdio } fails { std.sys.IoError, ricemath_roots.Error } {
    // The equation x^3 - 2x - 5 = 0 has a root between 2 and 3.
    let r = ricemath_roots.brent(2.0, 3.0, ricemath_roots.Options {}, { x => x * x * x - 2.0 * x - 5.0 })?
    std.sys.Stdio.write_out("root ${r.root} after ${r.evaluations} calls\n")?

    // An interval with no sign change is an error, not a wrong answer.
    let text = try { "root ${ricemath_roots.brent(-1.0, 1.0, ricemath_roots.Options {}, { x => x * x + 1.0 })?.root}" } catch {
        ricemath_roots.Error.NoSignChange { f_lo, f_hi, .. } => "no sign change: the ends give $f_lo and $f_hi",
        ricemath_roots.Error.NonFiniteValue { x, .. } => "the function gives no finite value at $x",
        ricemath_roots.Error.InvalidInput { reason } => reason.clone(),
        ricemath_roots.Error.IterationLimit { best, .. } => "too few steps; the best estimate is $best"
    }
    std.sys.Stdio.write_out("$text\n")?
}
```

Run it with `blood run example.main`. Output:

```text
root 2.0945514815427506 after 19 calls
no sign change: the ends give 2.0 and 2.0
```

## Options

`Options {}` has the default settings. Change only the fields that you need, for example `Options { xtol: 1e-6 }`. For `f32`, the type is `OptionsF32`.

- `xtol`: the absolute part of the tolerance (unit U). The default is `2e-12`.
- `rtol`: the relative part of the tolerance. It has no unit. The default is 4 times the machine epsilon of the number type.
- `max_iter`: the largest number of iterations. The default is 100.

A solver stops when the interval is at most `xtol + rtol * |x|` wide. The field `stop` of a result says why it stopped:
`ExactZero` (the function gave exactly 0), `Tolerance` (the interval is small enough) or `NoProgress` (no number is left between the two ends).

## Errors

A call that finds no root fails with `Error` (`ErrorF32` for `f32`). Send it on with `?`, or read it with `try { .. } catch { .. }` as in the example. The cases are:

- `NoSignChange { lo, hi, f_lo, f_hi }`: the values at the two ends have the same sign. `f_lo` and `f_hi` are these values. Choose another interval, or use `expand_bracket`.
- `NonFiniteValue { x, value }`: your function gave NaN or infinity at `x`.
- `InvalidInput { reason }`: an input or an option is not valid. `reason` says which.
- `IterationLimit { best, bracket, iterations, evaluations }`: the search used `max_iter` iterations. `best` is the best estimate, and `bracket` still holds a root.

## Functions

The functions are in the namespace `ricemath_roots`. Your function `f` is always the last input, as a closure such as `{ x => x * x - 2.0 }`.
Each function has a form for `f64` and a form for `f32` with `_f32` at the end of its name. The types of the second form are `OptionsF32`, `RootF32`, `BracketF32` and `ErrorF32`.

Unit U is the unit of input x. Unit V is the unit of your function value.
The library does not choose or convert units. Relative tolerances and counts have no unit.

### bisect

**In plain words:** Finds a root by cutting the interval in half again and again. Use it when you want the simplest and most certain method. It is slow, but it always works on a valid bracket.

**Call:** `bisect(a, b, options, f)` for `f64`, `bisect_f32(a, b, options, f)` for `f32`.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. You can give them in any order.
- `options`: the settings (see [Options](#options)). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

**Result:** The root (unit U) in `root`, the function value there (unit V) in `value`, the last interval in `bracket`, the counts `iterations` and `evaluations`, and the reason `stop`, as a `Root`.

**It fails when:** `f(a)` and `f(b)` have the same sign and neither is 0; an end is not finite; an option is not valid; `f` returns NaN or infinity; or the search uses `max_iter` iterations before it meets the tolerance.

### brent

**In plain words:** Finds a root in an interval quickly and safely. Use it as your first choice when you have a bracket and no derivative.

**Call:** `brent(a, b, options, f)` for `f64`, `brent_f32(a, b, options, f)` for `f32`.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. You can give them in any order.
- `options`: the settings (see [Options](#options)). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

**Result:** The root (unit U) in `root`, the function value there (unit V) in `value`, the last interval in `bracket`, the counts `iterations` and `evaluations`, and the reason `stop`, as a `Root`.

**It fails when:** `f(a)` and `f(b)` have the same sign and neither is 0; an end is not finite; an option is not valid; `f` returns NaN or infinity; or the search uses `max_iter` iterations before it meets the tolerance.

### toms748

**In plain words:** Finds a root in an interval with few calls of your function. Use it when each call is slow or costly.

**Call:** `toms748(a, b, options, f)` for `f64`, `toms748_f32(a, b, options, f)` for `f32`.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. You can give them in any order.
- `options`: the settings (see [Options](#options)). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

**Result:** The root (unit U) in `root`, the function value there (unit V) in `value`, the last interval in `bracket`, the counts `iterations` and `evaluations`, and the reason `stop`, as a `Root`.

**It fails when:** `f(a)` and `f(b)` have the same sign and neither is 0; an end is not finite; an option is not valid; `f` returns NaN or infinity; or the search uses `max_iter` iterations before it meets the tolerance.

### chandrupatla

**In plain words:** Finds a root in an interval with a good mix of speed and safety. Use it when you want a method that is quick on smooth functions and still safe on hard ones.

**Call:** `chandrupatla(a, b, options, f)` for `f64`, `chandrupatla_f32(a, b, options, f)` for `f32`.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. You can give them in any order.
- `options`: the settings (see [Options](#options)). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

**Result:** The root (unit U) in `root`, the function value there (unit V) in `value`, the last interval in `bracket`, the counts `iterations` and `evaluations`, and the reason `stop`, as a `Root`.

**It fails when:** `f(a)` and `f(b)` have the same sign and neither is 0; an end is not finite; an option is not valid; `f` returns NaN or infinity; or the search uses `max_iter` iterations before it meets the tolerance.

### itp

**In plain words:** Finds a root in an interval and bounds the work that it needs. Use it when you want a fast method with a firm limit on the number of steps.

**Call:** `itp(a, b, options, f)` for `f64`, `itp_f32(a, b, options, f)` for `f32`.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. You can give them in any order.
- `options`: the settings (see [Options](#options)). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

**Result:** The root (unit U) in `root`, the function value there (unit V) in `value`, the last interval in `bracket`, the counts `iterations` and `evaluations`, and the reason `stop`, as a `Root`.

**It fails when:** `f(a)` and `f(b)` have the same sign and neither is 0; an end is not finite; an option is not valid; `f` returns NaN or infinity; or the search uses `max_iter` iterations before it meets the tolerance.

### ridders

**In plain words:** Finds a root in an interval with a smooth, steady search. Use it when the function is smooth and you want a simple method that is faster than halving.

**Call:** `ridders(a, b, options, f)` for `f64`, `ridders_f32(a, b, options, f)` for `f32`.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. You can give them in any order.
- `options`: the settings (see [Options](#options)). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

**Result:** The root (unit U) in `root`, the function value there (unit V) in `value`, the last interval in `bracket`, the counts `iterations` and `evaluations`, and the reason `stop`, as a `Root`.

**It fails when:** `f(a)` and `f(b)` have the same sign and neither is 0; an end is not finite; an option is not valid; `f` returns NaN or infinity; or the search uses `max_iter` iterations before it meets the tolerance.

### newton

**In plain words:** Finds a root when you can also give the slope of the function. Use it when the slope is easy to write and you have a good first guess.

**Call:** `newton(a, b, x0, options, f)` for `f64`, `newton_f32(a, b, x0, options, f)` for `f32`. `f` gives the pair (value, slope).

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns the pair `(f(x), f'(x))`; the slope `f'(x)` has unit V per U. It must return a finite function value.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. `f` must change sign between them.
- `x0`: the first guess (unit U). It is finite and inside the closed interval.
- `options`: the settings (see [Options](#options)). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

**Result:** The root (unit U) in `root`, the function value there (unit V) in `value`, the last interval in `bracket`, the counts `iterations` and `evaluations`, and the reason `stop`, as a `Root`.

**It fails when:** an end or `x0` is not finite; `x0` is outside the interval; an option is not valid; the values at the ends have the same sign and neither is 0; `f` returns a NaN or infinite function value; or the search uses `max_iter` iterations first.

### halley

**In plain words:** Finds a root when you can give the slope and the slope of the slope. Use it when both are easy to write and you want fewer steps.

**Call:** `halley(a, b, x0, options, f)` for `f64`, `halley_f32(a, b, x0, options, f)` for `f32`. `f` gives (value, slope, slope of the slope).

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns the triple `(f(x), f'(x), f''(x))`; the second derivative has unit V per U squared. It must return a finite function value.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. `f` must change sign between them.
- `x0`: the first guess (unit U). It is finite and inside the closed interval.
- `options`: the settings (see [Options](#options)). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

**Result:** The root (unit U) in `root`, the function value there (unit V) in `value`, the last interval in `bracket`, the counts `iterations` and `evaluations`, and the reason `stop`, as a `Root`.

**It fails when:** an end or `x0` is not finite; `x0` is outside the interval; an option is not valid; the values at the ends have the same sign and neither is 0; `f` returns a NaN or infinite function value; or the search uses `max_iter` iterations first.

### expand_bracket

**In plain words:** Looks for an interval with a sign change when you only know a place to start. It makes the interval wider again and again, around the same centre. Use it before `brent` or `bisect`.

**Call:** `expand_bracket(a, b, factor, max_steps, f)` for `f64`, `expand_bracket_f32(a, b, factor, max_steps, f)` for `f32`.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
- `a` and `b`: the start interval (unit U). Both are finite. You can give them in any order.
- `factor`: how much the width grows at each step. It is dimensionless, finite and greater than 1. A value of 2 doubles the width.
- `max_steps`: the largest number of widening steps. It is a count. It can be 0, and then the function only checks the start interval.

**Result:** The ends `lo` and `hi` (unit U), the values `f_lo` and `f_hi` there (unit V) and the count `evaluations`, as a `Bracket`.

**It fails when:** `factor` is not finite or is not greater than 1; an end is not finite (also after a widening that overflows); `f` returns NaN or infinity; or no zero and no sign change appear within `max_steps`.

## What is not here

These functions of the Rust library are not in Blood: systems of equations, roots of polynomials, counts of real roots, many intervals in one call, and the derivative of a root.

Not in this language: attach_derivative, solve_system, solve_system_with_jacobian, quadratic_roots, cubic_roots, polynomial_roots, polynomial_root_errors, polynomial_roots_work_len, square_free_part, has_multiple_root, sturm_sequence, count_real_roots, count_real_roots_rational, count_real_roots_in, count_real_roots_in_rational, count_positive_roots, count_negative_roots, sign_changes, root_bound, isolate_real_roots, refine_real_roots, real_roots, bisect_batch, chandrupatla_batch, batch_kernel

## Source

The source is in the folder [blood/](https://github.com/ricemath/ricemath-roots/blob/main/blood).

## Release notes

- Not released yet: a pilot with eight solvers and bracket expansion, for `f64` and `f32`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
