# ricemath-roots

**Languages:** [Rust](https://github.com/ricemath/ricemath-roots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-roots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-roots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-roots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-roots/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-roots/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-roots/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-roots/blob/main/docs/pages/under-construction.md#java) | [Ada](https://github.com/ricemath/ricemath-roots/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-roots/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-roots/blob/main/docs/pages/under-construction.md#fortran) | [COBOL](https://github.com/ricemath/ricemath-roots/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-roots/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-roots/blob/main/docs/pages/under-construction.md#csharp) | [Excel (under construction)](https://github.com/ricemath/ricemath-roots/blob/main/docs/pages/under-construction.md#excel) | [PHP (under construction)](https://github.com/ricemath/ricemath-roots/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-roots/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-roots/blob/main/docs/pages/under-construction.md#vb)

## In plain words

Many problems ask this question: for which input does a calculation give zero? This library answers it. The answer is called a root. For example, you know the balance of a loan after 12 months, and you want the interest rate that makes the balance zero. You write the calculation as a function. You give the library an interval where the answer must be. It returns the number that you want. Engineers, scientists and programmers use it. It works in Rust, and the pages of other languages show the same functions.

## Words to know

- **Function:** a rule that takes one number and gives one number. You write it in your own code.
- **Root:** an input for which the function gives zero.
- **Interval:** the range of numbers between two ends, `a` and `b`.
- **Bracket:** an interval where the function has a different sign at each end. The sign is plus or minus. A continuous function must be zero somewhere inside a bracket.
- **Continuous:** a function with no jump. You can draw it without lifting the pen.
- **Sign change:** the function is positive at one end and negative at the other end.
- **Pole:** a point where the function goes to infinity. The sign changes there, but there is no root.
- **Tolerance:** how small the final interval must be. A smaller tolerance gives a more exact answer and needs more work.
- **Iteration:** one round of the search. Each round makes the interval smaller or the estimate better.
- **Evaluation:** one call of your function.
- **Derivative:** the slope of the function. It tells how fast the output changes when the input changes.
- **Second derivative:** the slope of the slope.
- **Bisection:** cut the interval in half again and again.
- **Interpolation:** use values that you already know to guess a good next point.
- **NaN:** "not a number". It is the result of an invalid calculation, such as 0 divided by 0.
- **`f64` and `f32`:** two sizes of decimal number. `f64` is more exact.
- **Dimensionless:** a number with no unit.
- **`no_std`:** the library can run on a small device that has no operating system.
- **Unit U and unit V:** this page uses U for the unit of the input `x` and V for the unit of the output `f(x)`. The library does not check units.

## Find a root in an interval

These functions need an interval with a sign change. They never leave the interval. They need no derivative. Pick `brent` when you do not know which one to use.

### bisect

**In plain words:** Finds a root by cutting the interval in half again and again. Use it when you want the simplest and most certain method. It is slow, but it always works on a valid bracket.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. You can give them in any order.
- `options`: the settings (see `Options::default`). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

**Result:** The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped.

**It fails when:** `f(a)` and `f(b)` have the same sign and neither is 0; an end is not finite; an option is not valid; `f` returns NaN or infinity; or the search uses `max_iter` iterations before it meets the tolerance.

**Method:** Bisection: it halves the interval and keeps the half with the sign change.

### brent

**In plain words:** Finds a root in an interval quickly and safely. Use it as your first choice when you have a bracket and no derivative.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. You can give them in any order.
- `options`: the settings (see `Options::default`). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

**Result:** The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped.

**It fails when:** `f(a)` and `f(b)` have the same sign and neither is 0; an end is not finite; an option is not valid; `f` returns NaN or infinity; or the search uses `max_iter` iterations before it meets the tolerance.

**Method:** Brent's method: it uses interpolation and falls back to halving when the interpolation is poor.

### toms748

**In plain words:** Finds a root in an interval with few calls of your function. Use it when each call is slow or costly.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. You can give them in any order.
- `options`: the settings (see `Options::default`). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

**Result:** The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped.

**It fails when:** `f(a)` and `f(b)` have the same sign and neither is 0; an end is not finite; an option is not valid; `f` returns NaN or infinity; or the search uses `max_iter` iterations before it meets the tolerance.

**Method:** TOMS 748: it uses higher-order interpolation inside the bracket and keeps the bracket valid.

### chandrupatla

**In plain words:** Finds a root in an interval with a good mix of speed and safety. Use it when you want a method that is quick on smooth functions and still safe on hard ones.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. You can give them in any order.
- `options`: the settings (see `Options::default`). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

**Result:** The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped.

**It fails when:** `f(a)` and `f(b)` have the same sign and neither is 0; an end is not finite; an option is not valid; `f` returns NaN or infinity; or the search uses `max_iter` iterations before it meets the tolerance.

**Method:** Chandrupatla's method: it uses quadratic interpolation and falls back to halving.

### itp

**In plain words:** Finds a root in an interval and bounds the work that it needs. Use it when you want a fast method with a firm limit on the number of steps.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. You can give them in any order.
- `options`: the settings (see `Options::default`). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

**Result:** The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped.

**It fails when:** `f(a)` and `f(b)` have the same sign and neither is 0; an end is not finite; an option is not valid; `f` returns NaN or infinity; or the search uses `max_iter` iterations before it meets the tolerance.

**Method:** ITP (interpolate, truncate, project): it interpolates, then moves the guess toward the middle of the interval.

### ridders

**In plain words:** Finds a root in an interval with a smooth, steady search. Use it when the function is smooth and you want a simple method that is faster than halving.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. You can give them in any order.
- `options`: the settings (see `Options::default`). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

**Result:** The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped.

**It fails when:** `f(a)` and `f(b)` have the same sign and neither is 0; an end is not finite; an option is not valid; `f` returns NaN or infinity; or the search uses `max_iter` iterations before it meets the tolerance.

**Method:** Ridders' method: it uses exponential interpolation and keeps a bracket as a safeguard.

## Find a root with derivatives

These functions are fast when you know the slope of your function. When a derivative step is not safe, they use bisection instead. A zero or infinite derivative is not an error.

### newton

**In plain words:** Finds a root when you can also give the slope of the function. Use it when the slope is easy to write and you have a good first guess.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns the pair `(f(x), f'(x))`; the slope `f'(x)` has unit V per U. It must return a finite function value.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. `f` must change sign between them.
- `x0`: the first guess (unit U). It is finite and inside the closed interval.
- `options`: the settings (see `Options::default`). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

**Result:** The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped.

**It fails when:** an end or `x0` is not finite; `x0` is outside the interval; an option is not valid; the values at the ends have the same sign and neither is 0; `f` returns a NaN or infinite function value; or the search uses `max_iter` iterations first.

**Method:** Newton's method: it follows the tangent line, and it uses bisection when a step is refused.

### halley

**In plain words:** Finds a root when you can give the slope and the slope of the slope. Use it when both are easy to write and you want fewer steps.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns the triple `(f(x), f'(x), f''(x))`; the second derivative has unit V per U squared. It must return a finite function value.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. `f` must change sign between them.
- `x0`: the first guess (unit U). It is finite and inside the closed interval.
- `options`: the settings (see `Options::default`). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

**Result:** The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped.

**It fails when:** an end or `x0` is not finite; `x0` is outside the interval; an option is not valid; the values at the ends have the same sign and neither is 0; `f` returns a NaN or infinite function value; or the search uses `max_iter` iterations first.

**Method:** Halley's method: it uses the first and second derivatives for each step, and it uses bisection when a step is refused.

## Find an interval

Use this function when you have no interval yet.

### expand_bracket

**In plain words:** Looks for an interval with a sign change when you only know a place to start. It makes the interval wider again and again, around the same centre. Use it before `brent` or `bisect`.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
- `a` and `b`: the start interval (unit U). Both are finite. You can give them in any order.
- `factor`: how much the width grows at each step. It is dimensionless, finite and greater than 1. A value of 2 doubles the width.
- `max_steps`: the largest number of widening steps. It is a count. It can be 0, and then the function only checks the start interval.

**Result:** The ends `lo` and `hi` (unit U), the values `f_lo` and `f_hi` (unit V), and the number of calls of `f`. Give `lo` and `hi` to a solver.

**It fails when:** `factor` is not finite or is not greater than 1; an end is not finite (also after a widening that overflows); `f` returns NaN or infinity; or no zero and no sign change appear within `max_steps`.

**Method:** Widening about a fixed centre: each step multiplies the width by `factor`, and it needs two calls of `f`.

## Settings

`Options` holds the tolerances and the step limit that every solver uses. `Options::default` gives safe values. Change a field after that.

### Options::default

**In plain words:** Gives you the standard settings. Use it when you have no special need. You can change one field after that.

**Inputs:**
- None.

**Result:** An `Options` value with `xtol` = 2e-12 (unit U), `rtol` = 4 times the machine epsilon of the number type (dimensionless) and `max_iter` = 100.

**It fails when:** It does not fail.

**Method:** It returns fixed values.

### Options::tolerance

**In plain words:** Tells you how narrow the final interval must be at a given point. Use it when you want to compare an answer with the tolerance.

**Inputs:**
- `x`: the estimate (unit U). It is finite.

**Result:** The allowed width (unit U): `xtol` plus `rtol` times the absolute value of `x`.

**It fails when:** It does not check the settings. It can overflow when the numbers are very large.

**Method:** One sum and one product.

### Options::converged

**In plain words:** Tells you if an interval is narrow enough. Use it when you want to test a bracket by yourself.

**Inputs:**
- `a` and `b`: the ends of the interval (unit U). Both are finite. You can give them in any order.
- `x`: the estimate (unit U). It is finite.

**Result:** `true` when the width of the interval is at most the tolerance at `x`; otherwise `false`.

**It fails when:** It does not fail. A very wide interval can overflow the width.

**Method:** It compares the width with `Options::tolerance`.

### Options::validate

**In plain words:** Checks that your settings make sense. Use it after you change a field.

**Inputs:**
- The settings: `xtol` and `rtol` are finite and at least 0, and `max_iter` is at least 1.

**Result:** Nothing, when the settings are valid.

**It fails when:** `xtol` or `rtol` is negative, NaN or infinite, or `max_iter` is 0. It reports the first wrong field, in that order.

**Method:** It tests each field.

## Many roots at once

These functions solve many intervals in one call. Each interval gives the same bits as the single function. They are in the `batch` module.

### bisect_batch

**In plain words:** Solves many intervals with bisection in one call. Use it when you have many similar problems.

**Inputs:**
- `f`: your function for a group of points. It takes `first` (the index of the first point), the list of points `xs` (unit U) and a list `values` (unit V) that it must fill. `xs` holds at most 64 points. A point of a finished interval can be 0; ignore its value.
- `a` and `b`: lists of the interval ends (unit U). Both have the same length as `out`.
- `options`: the settings (see `Options::default`). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.
- `out`: a list of results, one for each interval. The function writes into it.

**Result:** Nothing, when the call runs. Each place of `out` holds the result of one interval, the same as the single function gives.

**It fails when:** the lists `a`, `b` and `out` have different lengths (then `f` is not called). An interval can also fail, with the same causes as the single function; that error goes into its place in `out`.

**Method:** Bisection on each interval.

### chandrupatla_batch

**In plain words:** Solves many intervals with Chandrupatla's method in one call. Use it when you have many similar problems and the functions are smooth.

**Inputs:**
- `f`: your function for a group of points. It takes `first` (the index of the first point), the list of points `xs` (unit U) and a list `values` (unit V) that it must fill. `xs` holds at most 64 points. A point of a finished interval can be 0; ignore its value.
- `a` and `b`: lists of the interval ends (unit U). Both have the same length as `out`.
- `options`: the settings (see `Options::default`). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.
- `out`: a list of results, one for each interval. The function writes into it.

**Result:** Nothing, when the call runs. Each place of `out` holds the result of one interval, the same as the single function gives.

**It fails when:** the lists `a`, `b` and `out` have different lengths (then `f` is not called). An interval can also fail, with the same causes as the single function; that error goes into its place in `out`.

**Method:** Chandrupatla's method on each interval.

### batch_kernel

**In plain words:** Tells you which code the batch functions use on your computer. Use it when you want to know if a faster code path is on.

**Inputs:**
- None.

**Result:** A name: `scalar`, `x86-64-v3 avx2` or `aarch64 neon`.

**It fails when:** It does not fail. Without the optional `simd` feature the name is always `scalar`.

**Method:** It reads the code path that was selected.

## Roots that depend on a parameter

Use this function when your problem has a parameter and you also want to know how the root changes with it.

### attach_derivative

**In plain words:** Tells you how a root moves when a parameter moves. Use it after you solve a problem with plain numbers.

**Inputs:**
- `root`: the root that you found (unit U). It is finite.
- `residual`: the value of `f(root, p)` that you calculate with the root as a constant and the parameters as dual numbers (unit V).
- `slope`: the slope `df/dx` at the root (unit V per U). It is finite and not 0.

**Result:** A dual number with the value of `root` and the derivatives of the root with respect to the parameters. Each one is minus the residual part divided by the slope.

**It fails when:** it gives no result (`None`) when `root`, the residual value or `slope` is not finite, or when `slope` is 0. A multiple root has slope 0. The function does not check that the residual is small. You must do that.

**Method:** The implicit function rule.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
