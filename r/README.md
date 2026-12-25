# ricemathroots (R)

An R package that finds roots of a function. It calls the C library in `capi/`
(header `capi/include/ricemath_roots.h`) through `.Call` wrappers in `src/roots.c`.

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

## Build and test

From the repository root, with the static library of the C API:

    cargo build --release -p ricemath-roots-capi
    R CMD INSTALL r
    Rscript -e 'testthat::test_dir("r/tests/testthat")'

The tests read `tests/fixtures/problems.tsv`. `tools/gate.sh` runs these steps.
