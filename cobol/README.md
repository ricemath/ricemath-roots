# ricemath-roots for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-roots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-roots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-roots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-roots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-roots/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-roots/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-roots/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-roots/blob/main/docs/pages/under-construction.md#java) | [Ada](https://github.com/ricemath/ricemath-roots/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-roots/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-roots/blob/main/docs/pages/under-construction.md#fortran) | [COBOL](https://github.com/ricemath/ricemath-roots/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-roots/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-roots/blob/main/docs/pages/under-construction.md#csharp) | [Excel (under construction)](https://github.com/ricemath/ricemath-roots/blob/main/docs/pages/under-construction.md#excel) | [PHP (under construction)](https://github.com/ricemath/ricemath-roots/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-roots/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-roots/blob/main/docs/pages/under-construction.md#vb)

Find where a function crosses zero, from a COBOL program. You give an interval with a sign change, and the library returns the root. It works over the C library of this project and needs GnuCOBOL 3 or later.

## What it does

Nine solvers, each in `double` form (`COMP-2`) and `float` form (`COMP-1`, names end in `_f32`). A solver never leaves the interval you give.

## Install

1. Install GnuCOBOL 3 or later (`cobc`).
2. Build the C library: `cargo build --release -p ricemath-roots-capi`.
3. Copy the folder `cobol/` next to your program. It has `copybooks/` and `src/trampoline.c`.
4. Build your program:

```
cobc -x -free -I cobol/copybooks my-program.cob cobol/src/trampoline.c \
    -L target/release -lricemath_roots_capi -lm -ldl -lpthread
```

Use `COPY "ricemath-roots-status.cpy".` and `COPY "ricemath-roots-structs.cpy".`. `COMP-2` is `double`, `COMP-1` is `float`, `PIC 9(9) COMP-5` is a 32-bit unsigned integer and `PIC S9(9) COMP-5` is a 32-bit signed integer. Pass scalars `BY VALUE` and records `BY REFERENCE`.

## Your function

The library wants a C function that takes `x` by value. A COBOL program takes every argument by reference. So `src/trampoline.c` has six small C functions (`rmc_fn`, `rmc_fn_f32`, `rmc_fn_d1`, `rmc_fn_d1_f32`, `rmc_fn_d2`, `rmc_fn_d2_f32`) that call your COBOL program.

1. Write a COBOL program with the arguments `x`, a user pointer and the result fields (`value`, then `d1` and `d2` for Newton and Halley), all by reference.
2. Use `SET RM-TRAMP-ENTRY TO ENTRY "MY-FUNCTION"`. `RM-TRAMP-USER` holds your own data pointer.
3. Get the C function with `CALL "rmc_addr_fn" RETURNING PTR`. Pass `PTR` `BY VALUE` as the function and `RM-TRAMP-CTX` `BY REFERENCE` as the context.

**No solver can be called with a bare `PROCEDURE-POINTER` to a COBOL program.** This holds for all nine solvers in the plain, `_f32` and `_detail` forms. They need the C functions above. These need no callback and are called with `CALL`: `rm_roots_options_default`, `rm_roots_options_default_f32`, `rm_roots_status_name`, `rm_roots_version`. `attach_derivative` is not in this language.

## Example

```
CALL "rmc_addr_fn" RETURNING FN-PTR
CALL "rm_roots_options_default" USING BY REFERENCE RM-OPTIONS RETURNING STATUS-CODE
SET RM-TRAMP-ENTRY TO ENTRY "SQUARE-MINUS-TWO"
CALL "rm_roots_brent" USING BY VALUE FN-PTR BY REFERENCE RM-TRAMP-CTX
    BY VALUE A BY VALUE B BY REFERENCE RM-OPTIONS BY REFERENCE RM-RESULT
    RETURNING STATUS-CODE
DISPLAY STATUS-CODE " " RM-RES-ROOT
```

With `SQUARE-MINUS-TWO` returning `x * x - 2`, `A` = 1 and `B` = 2, the status is 0 and the root is 1.41421356237309... (the square root of 2).

## Errors

Every function returns a 32-bit status. 0 is success. Any other value is an error, and the program goes on.

| Status | Name | Meaning |
|---|---|---|
| 0 | `RM-ROOTS-OK` | The result is written. |
| 1 | `RM-ROOTS-NO-SIGN-CHANGE` | The interval has no sign change. |
| 2 | `RM-ROOTS-NON-FINITE-VALUE` | Your function returned NaN or infinity. |
| 3 | `RM-ROOTS-INVALID-INPUT` | An input or an option is not valid. |
| 4 | `RM-ROOTS-ITERATION-LIMIT` | The search used `max_iter` steps. |
| 5 | `RM-ROOTS-NULL-POINTER` | A required pointer or function is null. |
| 6 | `RM-ROOTS-PANIC` | The library caught an internal fault. |
| 7 | `RM-ROOTS-UNKNOWN-ERROR` | An error that the library does not know. |

`rm_roots_status_name` gives the name of a code. The `_detail` form takes an `RM-ERROR` record: it fills the status, the numbers that matter and a text `RM-ERR-REASON`.

## Functions

Inputs for the solvers: `f`, your function (`x` in unit U, result in unit V, finite); `a` and `b`, the interval ends (unit U, finite, any order); `options`, with `xtol` and `rtol` finite and at least 0 and `max_iter` at least 1. Newton and Halley also take `x0`, a first guess (unit U) inside the interval, and `f` also gives `f'(x)` (unit V per U) and, for Halley, `f''(x)`. `expand_bracket` takes `factor` (finite, greater than 1) and `max_steps` instead of `options`.

Result: the root (unit U), the value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason the search stopped. `expand_bracket` gives `lo`, `hi`, `f_lo`, `f_hi` and the number of calls.

It fails when: the values at the ends have the same sign and neither is 0; an input is not finite or not valid; `f` returns NaN or infinity; or the search uses `max_iter` iterations first.

### bisect
`CALL \"rm_roots_bisect\"`, also `_f32` and `_detail`. Finds a root by cutting the interval in half again and again. Use it when you want the simplest and most certain method. It is slow, but it always works on a valid bracket. Bisection: it halves the interval and keeps the half with the sign change.

### brent
`CALL \"rm_roots_brent\"`, also `_f32` and `_detail`. Finds a root in an interval quickly and safely. Use it as your first choice when you have a bracket and no derivative. Brent's method: it uses interpolation and falls back to halving when the interpolation is poor.

### toms748
`CALL \"rm_roots_toms748\"`, also `_f32` and `_detail`. Finds a root in an interval with few calls of your function. Use it when each call is slow or costly. TOMS 748: it uses higher-order interpolation inside the bracket and keeps the bracket valid.

### chandrupatla
`CALL \"rm_roots_chandrupatla\"`, also `_f32` and `_detail`. Finds a root in an interval with a good mix of speed and safety. Use it when you want a method that is quick on smooth functions and still safe on hard ones. Chandrupatla's method: it uses quadratic interpolation and falls back to halving.

### itp
`CALL \"rm_roots_itp\"`, also `_f32` and `_detail`. Finds a root in an interval and bounds the work that it needs. Use it when you want a fast method with a firm limit on the number of steps. ITP (interpolate, truncate, project): it interpolates, then moves the guess toward the middle of the interval.

### ridders
`CALL \"rm_roots_ridders\"`, also `_f32` and `_detail`. Finds a root in an interval with a smooth, steady search. Use it when the function is smooth and you want a simple method that is faster than halving. Ridders' method: it uses exponential interpolation and keeps a bracket as a safeguard.

### newton
`CALL \"rm_roots_newton\"`, also `_f32` and `_detail`. Finds a root when you can also give the slope of the function. Use it when the slope is easy to write and you have a good first guess. Newton's method: it follows the tangent line, and it uses bisection when a step is refused.

### halley
`CALL \"rm_roots_halley\"`, also `_f32` and `_detail`. Finds a root when you can give the slope and the slope of the slope. Use it when both are easy to write and you want fewer steps. Halley's method: it uses the first and second derivatives for each step, and it uses bisection when a step is refused.

### expand_bracket
`CALL \"rm_roots_expand_bracket\"`, also `_f32` and `_detail`. Looks for an interval with a sign change when you only know a place to start. It makes the interval wider again and again, around the same centre. Use it before `brent` or `bisect`. Widening about a fixed centre: each step multiplies the width by `factor`, and it needs two calls of `f`.


## Release notes

### COBOL 0.1.0

- First release: copybooks, callback helpers, and tests over the C library.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-roots/issues).

The source is in the [cobol folder](https://github.com/ricemath/ricemath-roots/tree/main/cobol).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
