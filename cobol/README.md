# ricemath-roots for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-roots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-roots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-roots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-roots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-roots/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-roots/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-roots/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-roots/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-roots/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-roots/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-roots/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-roots/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-roots/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-roots/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-roots/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-roots/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-roots/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-roots/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-roots/blob/main/blood/README.md)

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
    -L target/release -Q -rdynamic -Q -Wl,--no-as-needed -Q -Wl,-rpath,target/release -lricemath_roots_capi -lm -ldl -lpthread
```

Use `COPY "ricemath-roots-status.cpy".` and `COPY "ricemath-roots-structs.cpy".`. `COMP-2` is `double`, `COMP-1` is `float`, `PIC 9(9) COMP-5` is a 32-bit unsigned integer and `PIC S9(9) COMP-5` is a 32-bit signed integer. Pass scalars `BY VALUE` and records `BY REFERENCE`.

## Your function

The library wants a C function that takes `x` by value. A COBOL program takes every argument by reference. So `src/trampoline.c` has six small C functions (`rmc_fn`, `rmc_fn_f32`, `rmc_fn_d1`, `rmc_fn_d1_f32`, `rmc_fn_d2`, `rmc_fn_d2_f32`) that call your COBOL program.

1. Write a COBOL program with the arguments `x`, a user pointer and the result fields (`value`, then `d1` and `d2` for Newton and Halley), all by reference.
2. Use `SET RM-TRAMP-ENTRY TO ENTRY "MY-FUNCTION"`. `RM-TRAMP-USER` holds your own data pointer.
3. Get the C function with `CALL "rmc_addr_fn" RETURNING PTR`. Pass `PTR` `BY VALUE` as the function and `RM-TRAMP-CTX` `BY REFERENCE` as the context.

`rm_roots_chandrupatla_detail_f32` and `rm_roots_expand_bracket_detail_f32` have names over 31 characters. Get each address with `CALL "rmc_addr_<name>"` (`rmc_addr_chandr_det_f32`, `rmc_addr_expand_det_f32`) and `CALL` that `PROCEDURE-POINTER`.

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
**In plain words:** Finds a root by cutting the interval in half again and again. Use it when you want the simplest and most certain method. It is slow, but it always works on a valid bracket.

**COBOL:** `CALL "rm_roots_bisect"`, also `_f32` and `_detail`.

### brent
**In plain words:** Finds a root in an interval quickly and safely. Use it as your first choice when you have a bracket and no derivative.

**COBOL:** `CALL "rm_roots_brent"`, also `_f32` and `_detail`.

### toms748
**In plain words:** Finds a root in an interval with few calls of your function. Use it when each call is slow or costly.

**COBOL:** `CALL "rm_roots_toms748"`, also `_f32` and `_detail`.

### chandrupatla
**In plain words:** Finds a root in an interval with a good mix of speed and safety. Use it when you want a method that is quick on smooth functions and still safe on hard ones.

**COBOL:** `CALL "rm_roots_chandrupatla"`, also `_f32` and `_detail`.

### itp
**In plain words:** Finds a root in an interval and bounds the work that it needs. Use it when you want a fast method with a firm limit on the number of steps.

**COBOL:** `CALL "rm_roots_itp"`, also `_f32` and `_detail`.

### ridders
**In plain words:** Finds a root in an interval with a smooth, steady search. Use it when the function is smooth and you want a simple method that is faster than halving.

**COBOL:** `CALL "rm_roots_ridders"`, also `_f32` and `_detail`.

### newton
**In plain words:** Finds a root when you can also give the slope of the function. Use it when the slope is easy to write and you have a good first guess.

**COBOL:** `CALL "rm_roots_newton"`, also `_f32` and `_detail`.

### halley
**In plain words:** Finds a root when you can give the slope and the slope of the slope. Use it when both are easy to write and you want fewer steps.

**COBOL:** `CALL "rm_roots_halley"`, also `_f32` and `_detail`.

### expand_bracket
**In plain words:** Looks for an interval with a sign change when you only know a place to start. It makes the interval wider again and again, around the same centre. Use it before `brent` or `bisect`.

**COBOL:** `CALL "rm_roots_expand_bracket"`, also `_f32` and `_detail`.
Not in this language yet: solve_system, solve_system_with_jacobian and their `_f32` twins (systems of equations). The C export exists; the COBOL copybook and call are not written yet.

Not in this language: attach_derivative

## Real root count and isolation

Coefficients are an array of 64-bit integers (`PIC S9(18) COMP-5`, constant term first, degree 30 at most) and its length. Call the C functions by name, as in `cobol/test/sturm.cob`. The status 8 (`RM-ROOTS-OVERFLOW` in the copybook) means that the exact arithmetic overflowed; status 3 is an invalid input, and status 5 a null pointer.

- `rm_roots_count_real_roots`, `rm_roots_count_positive_roots`, `rm_roots_count_negative_roots`, `rm_roots_sign_changes`: a 32-bit count (`PIC 9(9) COMP-5`).
- `rm_roots_has_multiple_root`, `rm_roots_root_bound`, `rm_roots_count_real_roots_rational`, `rm_roots_count_real_roots_in`, `rm_roots_count_real_roots_in_rational`.
- `rm_roots_isolate_real_roots`: pairs of `COMP-2` (lo, hi) for each root.
- `rm_roots_refine_real_roots`, `rm_roots_real_roots`: a table of pairs of `COMP-2` (root, width).

Pass the arrays and results `BY REFERENCE` and the lengths and interval ends `BY VALUE`. The test replays the reference file of the Sturm tests and checks one invalid input.

Not in COBOL: `sturm_sequence` and `square_free_part`. The C library does not export them, because their results are 128-bit integers.

### Polynomial roots
**In plain words:** Finds all roots of a polynomial with real coefficients, real and complex. Use it for degree 2 or more.

**COBOL:** `CALL "rm_roots_quadratic"` (`a b c` by value, then `re` and `im` tables of 2 `COMP-2`, then `RM-ERROR`), `CALL "rm_roots_cubic"` (`a b c d`, tables of 3), `CALL "rm_roots_polynomial"` (coefficients with the constant term first, the count as `BINARY-DOUBLE UNSIGNED` by value, `re`, `im`, the work table, its length, `max_iter`, `sweeps` and `RM-ERROR`), `CALL "rm_roots_polynomial_errors"` (coefficients, count, `re`, `im`, the table of bounds, `RM-ERROR`) and `CALL "rm_roots_polynomial_work_len"` (the degree by value, the length returned). All but the last also have an `_f32` form with `COMP-1` data. A bad input gives status 3 (`RM-ROOTS-INVALID-INPUT`) and a text in `RM-ERR-REASON`; a null pointer gives status 5. Units: the unit of the roots is the unit of `x`. The test `test/polynomial.cob` replays the polynomial reference file of `tests/` with the tolerance of the Rust test, and `CALL "rm_roots_polynomial_work_len" USING BY VALUE 4` returns 15.

## Release notes

### COBOL 0.1.0

- First release: copybooks, callback helpers, and tests over the C library.

The source is in the [cobol folder](https://github.com/ricemath/ricemath-roots/tree/main/cobol).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
