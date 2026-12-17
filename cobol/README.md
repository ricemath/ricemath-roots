# ricemath-roots for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-roots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-roots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-roots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-roots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-roots/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-roots/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-roots/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-roots/blob/main/docs/pages/under-construction.md#java) | [Ada](https://github.com/ricemath/ricemath-roots/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-roots/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-roots/blob/main/docs/pages/under-construction.md#fortran) | [COBOL](https://github.com/ricemath/ricemath-roots/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-roots/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-roots/blob/main/docs/pages/under-construction.md#csharp) | [Excel (under construction)](https://github.com/ricemath/ricemath-roots/blob/main/docs/pages/under-construction.md#excel) | [PHP (under construction)](https://github.com/ricemath/ricemath-roots/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-roots/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-roots/blob/main/docs/pages/under-construction.md#vb)

Find where a function crosses zero, from a COBOL program. You give an interval with a sign change, and the library returns the root. It works over the C library of this project and needs GnuCOBOL 3 or later.

## What it does

The library has nine solvers: bisection, Brent, TOMS 748, Chandrupatla, ITP, Ridders, safeguarded Newton, safeguarded Halley, and bracket expansion. Each one comes in `double` form (`COMP-2`) and `float` form (`COMP-1`, names end in `_f32`). The solvers never leave the interval you give.

## Install

1. Install GnuCOBOL 3 or later (`cobc`).
2. Build the C library: `cargo build --release -p ricemath-roots-capi`. This makes `target/release/libricemath_roots_capi.a`.
3. Copy the folder `cobol/` next to your program. It holds `copybooks/` (status codes, structs) and `src/trampoline.c` (callback helpers).
4. Build your program with the copybooks, the helper and the library:

```
cobc -x -free -I cobol/copybooks my-program.cob cobol/src/trampoline.c \
    -L target/release -lricemath_roots_capi -lm -ldl -lpthread
```

Use `COPY "ricemath-roots-status.cpy".` for the status codes and `COPY "ricemath-roots-structs.cpy".` for the records. In the records, `COMP-2` is `double`, `COMP-1` is `float`, `PIC 9(9) COMP-5` is a 32-bit unsigned integer and `PIC S9(9) COMP-5` is a 32-bit signed integer. Pass `double` and `float` scalars `BY VALUE`, and records `BY REFERENCE`.

## Your function

A COBOL program cannot be given to the library as it is. The library wants a C function that takes `x` by value and returns a number. A COBOL program takes every argument by reference and returns an integer. So the folder holds six small C functions (`rmc_fn`, `rmc_fn_f32`, `rmc_fn_d1`, `rmc_fn_d1_f32`, `rmc_fn_d2`, `rmc_fn_d2_f32`). Each one calls your COBOL program for you.

1. Write your function as a COBOL program with the arguments `x`, a user pointer and the result fields (`value`, then `d1` and `d2` for Newton and Halley), all by reference.
2. Put the program in the record `RM-TRAMP-CTX` with `SET RM-TRAMP-ENTRY TO ENTRY "MY-FUNCTION"`. A `PROCEDURE-POINTER` holds it. Put the pointer for your own data in `RM-TRAMP-USER`.
3. Get the address of the matching C function with `CALL "rmc_addr_fn" RETURNING PTR`, and pass `PTR` as the function, `BY VALUE`, and `RM-TRAMP-CTX` as the context, `BY REFERENCE`.

The functions that need your callback are all nine solvers, in the plain, `_f32` and `_detail` forms. **No solver can be called with a bare `PROCEDURE-POINTER` to a COBOL program.** They need the C functions above. The functions that need no callback are `rm_roots_options_default`, `rm_roots_options_default_f32`, `rm_roots_status_name` and `rm_roots_version`. They are called with `CALL` directly.

## Example

```
CALL "rmc_addr_fn" RETURNING FN-PTR
CALL "rm_roots_options_default" USING BY REFERENCE RM-OPTIONS
    RETURNING STATUS-CODE
SET RM-TRAMP-ENTRY TO ENTRY "SQUARE-MINUS-TWO"
CALL "rm_roots_brent" USING BY VALUE FN-PTR BY REFERENCE RM-TRAMP-CTX
    BY VALUE A BY VALUE B BY REFERENCE RM-OPTIONS BY REFERENCE RM-RESULT
    RETURNING STATUS-CODE
DISPLAY STATUS-CODE " " RM-RES-ROOT
```

With `SQUARE-MINUS-TWO` returning `x * x - 2`, `A` = 1 and `B` = 2, the status is 0 and the root is 1.41421356237309... (the square root of 2).

## Errors

Every function returns a status as a 32-bit integer. 0 is success. Any other value is an error, and the program goes on.

| Status | Name | Meaning |
|---|---|---|
| 0 | `RM-ROOTS-OK` | The result is written. |
| 1 | `RM-ROOTS-NO-SIGN-CHANGE` | The interval has no sign change. |
| 2 | `RM-ROOTS-NON-FINITE-VALUE` | Your function returned NaN or infinity. |
| 3 | `RM-ROOTS-INVALID-INPUT` | An input or an option is not valid. |
| 4 | `RM-ROOTS-ITERATION-LIMIT` | The search used `max_iter` steps. The best estimate is written. |
| 5 | `RM-ROOTS-NULL-POINTER` | A required pointer or function is null. |
| 6 | `RM-ROOTS-PANIC` | The library caught an internal fault. |
| 7 | `RM-ROOTS-UNKNOWN-ERROR` | An error that the library does not know. |

`rm_roots_status_name` gives the name of a code as a C string. For more data on an error, call the `_detail` form with an `RM-ERROR` record. It fills the status, the numbers that matter and a text `RM-ERR-REASON` for status 3.

## Functions

### bisect

**In plain words:** Finds a root by cutting the interval in half again and again. Use it when you want the simplest and most certain method. It is slow, but it always works on a valid bracket.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. You can give them in any order.
- `options`: the settings (see `Options::default`). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

**Result:** The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped.

**It fails when:** `f(a)` and `f(b)` have the same sign and neither is 0; an end is not finite; an option is not valid; `f` returns NaN or infinity; or the search uses `max_iter` iterations before it meets the tolerance.

**Method:** Bisection: it halves the interval and keeps the half with the sign change.

**COBOL:** `CALL "rm_roots_bisect"` and `CALL "rm_roots_bisect_f32"`; the `_detail` forms take one more argument, an error record.

### brent

**In plain words:** Finds a root in an interval quickly and safely. Use it as your first choice when you have a bracket and no derivative.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. You can give them in any order.
- `options`: the settings (see `Options::default`). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

**Result:** The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped.

**It fails when:** `f(a)` and `f(b)` have the same sign and neither is 0; an end is not finite; an option is not valid; `f` returns NaN or infinity; or the search uses `max_iter` iterations before it meets the tolerance.

**Method:** Brent's method: it uses interpolation and falls back to halving when the interpolation is poor.

**COBOL:** `CALL "rm_roots_brent"` and `CALL "rm_roots_brent_f32"`; the `_detail` forms take one more argument, an error record.

### toms748

**In plain words:** Finds a root in an interval with few calls of your function. Use it when each call is slow or costly.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. You can give them in any order.
- `options`: the settings (see `Options::default`). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

**Result:** The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped.

**It fails when:** `f(a)` and `f(b)` have the same sign and neither is 0; an end is not finite; an option is not valid; `f` returns NaN or infinity; or the search uses `max_iter` iterations before it meets the tolerance.

**Method:** TOMS 748: it uses higher-order interpolation inside the bracket and keeps the bracket valid.

**COBOL:** `CALL "rm_roots_toms748"` and `CALL "rm_roots_toms748_f32"`; the `_detail` forms take one more argument, an error record.

### chandrupatla

**In plain words:** Finds a root in an interval with a good mix of speed and safety. Use it when you want a method that is quick on smooth functions and still safe on hard ones.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. You can give them in any order.
- `options`: the settings (see `Options::default`). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

**Result:** The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped.

**It fails when:** `f(a)` and `f(b)` have the same sign and neither is 0; an end is not finite; an option is not valid; `f` returns NaN or infinity; or the search uses `max_iter` iterations before it meets the tolerance.

**Method:** Chandrupatla's method: it uses quadratic interpolation and falls back to halving.

**COBOL:** `CALL "rm_roots_chandrupatla"` and `CALL "rm_roots_chandrupatla_f32"`; the `_detail` forms take one more argument, an error record.

### itp

**In plain words:** Finds a root in an interval and bounds the work that it needs. Use it when you want a fast method with a firm limit on the number of steps.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. You can give them in any order.
- `options`: the settings (see `Options::default`). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

**Result:** The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped.

**It fails when:** `f(a)` and `f(b)` have the same sign and neither is 0; an end is not finite; an option is not valid; `f` returns NaN or infinity; or the search uses `max_iter` iterations before it meets the tolerance.

**Method:** ITP (interpolate, truncate, project): it interpolates, then moves the guess toward the middle of the interval.

**COBOL:** `CALL "rm_roots_itp"` and `CALL "rm_roots_itp_f32"`; the `_detail` forms take one more argument, an error record.

### ridders

**In plain words:** Finds a root in an interval with a smooth, steady search. Use it when the function is smooth and you want a simple method that is faster than halving.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. You can give them in any order.
- `options`: the settings (see `Options::default`). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

**Result:** The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped.

**It fails when:** `f(a)` and `f(b)` have the same sign and neither is 0; an end is not finite; an option is not valid; `f` returns NaN or infinity; or the search uses `max_iter` iterations before it meets the tolerance.

**Method:** Ridders' method: it uses exponential interpolation and keeps a bracket as a safeguard.

**COBOL:** `CALL "rm_roots_ridders"` and `CALL "rm_roots_ridders_f32"`; the `_detail` forms take one more argument, an error record.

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

**COBOL:** `CALL "rm_roots_newton"` and `CALL "rm_roots_newton_f32"`; the `_detail` forms take one more argument, an error record.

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

**COBOL:** `CALL "rm_roots_halley"` and `CALL "rm_roots_halley_f32"`; the `_detail` forms take one more argument, an error record.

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

**COBOL:** `CALL "rm_roots_expand_bracket"` and `CALL "rm_roots_expand_bracket_f32"`; the `_detail` forms take one more argument, an error record.

Not in this language: attach_derivative

## Release notes

Newest first.

### COBOL 0.1.0

- First release of the COBOL binding: copybooks, callback helpers, and tests over the C library.
- It gives the root solvers of the Rust core to COBOL programs.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-roots/issues).

The source is in the [cobol folder](https://github.com/ricemath/ricemath-roots/tree/main/cobol).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
