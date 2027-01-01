# roots, for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-roots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-roots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-roots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-roots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-roots/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-roots/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-roots/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-roots/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-roots/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-roots/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-roots/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-roots/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-roots/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-roots/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-roots/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-roots/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-roots/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-roots/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-roots/blob/main/blood/README.md)

Many problems ask this question: for which input does a calculation give zero? This library answers it. The answer is called a root. For example, you know the balance of a loan after 12 months, and you want the interest rate that makes the balance zero. You write the calculation as a function. You give the library an interval where the answer must be. It returns the number that you want. Engineers, scientists and programmers use it. This page is for R. The same functions exist in other languages: use the Languages line above.

An R package that finds roots of a function. It calls the C library in `capi/`
(header `capi/include/ricemath_roots.h`) through `.Call` wrappers in `src/roots.c`.

## Install

You need Rust with cargo, R and a C compiler. The package is not published.

From the root of the repository, build the C static library, then install the R package:

    cargo build --release -p ricemath-roots-capi
    R CMD INSTALL r

## Functions

- Bracketed: `roots_bisect`, `roots_brent`, `roots_toms748`, `roots_chandrupatla`,
  `roots_itp`, `roots_ridders`. Call `roots_brent(f, a, b)`.
- With derivatives: `roots_newton` (f returns `c(value, d1)`) and `roots_halley`
  (f returns `c(value, d1, d2)`). Give a start value `x0`.
- `roots_expand_bracket` grows a bracket until it has a sign change.
- Polynomials: `roots_quadratic(a, b, c)`, `roots_cubic(a, b, c, d)`,
  `roots_polynomial(coefficients, max_iter = 100)` (constant term first),
  `roots_polynomial_errors(coefficients, re, im)` and `roots_polynomial_work_len(degree)`.
  Each gives a list with `re` and `im` (the roots) and `status`; `roots_polynomial_errors` also
  gives `errors`. Example: `roots_polynomial(c(-2, 0, 1))$re` is `1.414214` and `-1.414214`.
  An invalid input, such as `roots_quadratic(0, 1, 1)`, raises a `ricemath_roots_error`,
  or with `on_error = "status"` it returns the list with `status` 3.
- Helpers `roots_options_default`, `roots_status_name`, `roots_version`. All solvers take
  `single = TRUE` for 32 bit arithmetic.

## Real root count and isolation

The functions take whole-number coefficients (constant term first, degree 30 at most; no unit). Roots and interval ends have the unit of x. A number that is not whole raises an error of class `ricemath_roots_invalid_input`; an overflow of the exact arithmetic raises `ricemath_roots_overflow`.

- `roots_count_real_roots(c)`: the distinct real roots, as an integer. Example: `roots_count_real_roots(c(1, -3, 0, 1))` gives `3`.
- `roots_count_positive_roots(c)`, `roots_count_negative_roots(c)`, `roots_sign_changes(c)`: integers.
- `roots_has_multiple_root(c)`: `TRUE` when a root repeats.
- `roots_root_bound(c)`: a number B so that every real root is in [-B, B].
- `roots_count_real_roots_rational(num, den)`, `roots_count_real_roots_in(c, a_num, a_den, b_num, b_den)`, `roots_count_real_roots_in_rational(num, den, a_num, a_den, b_num, b_den)`: counts, the interval is (a, b].
- `roots_isolate_real_roots(c)`: a matrix with columns `lo` and `hi`, one row for each root.
- `roots_refine_real_roots(c, intervals, tolerance)` and `roots_real_roots(c)`: a matrix with columns `root` and `width`.

Not in R: `sturm_sequence` and `square_free_part`. The C library does not export them, because their results are 128-bit integers.
- Systems of n equations in n unknowns (n from 1 to 50): `roots_solve_system(f, x0)` and
  `roots_solve_system_with_jacobian(f, jac, x0)`. `f(x)` returns the n residuals; `jac(x)` returns the n*n
  Jacobian row by row. Options `f_tol`, `x_tol`, `max_evals`, `scale`, `step`; `single = TRUE` gives 32 bit
  arithmetic (the `_f32` twin). The result is a list with `x`, `f`, `stop`, `residual`, `condition` and the
  counters. An R error in `f` or a wrong count of numbers is a refused point (status 3, class
  `ricemath_roots_error`); it never crosses the C call. Helpers: `roots_system_options_default`,
  `roots_system_work_len`.

## Errors

A bracket with no sign change does not stop R. By default the call raises an R error of
class `ricemath_roots_error`. With `on_error = "status"` it returns a list whose `status`
is 1. An error in your function is caught the same way.

## Technical notes

Run the tests with:

    Rscript -e 'testthat::test_dir("r/tests/testthat")'

The tests read `tests/fixtures/problems.tsv`. `tools/gate.sh` runs these steps.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
