# ricemathroots (R)

An R package that finds roots of a function. It calls the C library in `capi/`
(header `capi/include/ricemath_roots.h`) through `.Call` wrappers in `src/roots.c`.

## Functions

- Bracketed: `roots_bisect`, `roots_brent`, `roots_toms748`, `roots_chandrupatla`,
  `roots_itp`, `roots_ridders`. Call `roots_brent(f, a, b)`.
- With derivatives: `roots_newton` (f returns `c(value, d1)`) and `roots_halley`
  (f returns `c(value, d1, d2)`). Give a start value `x0`.
- `roots_expand_bracket` grows a bracket until it has a sign change.
- `roots_options_default`, `roots_status_name`, `roots_version`.
- Every function has `single = TRUE` for 32 bit arithmetic.

## Errors

A bracket with no sign change does not stop R. By default the call raises an R error of
class `ricemath_roots_error`. With `on_error = "status"` it returns a list whose `status`
is 1. An error inside your function is caught the same way, and does not unwind through
the C library.

## Build and test

The package needs the static library of the C API. From the repository root:

    cargo build --release -p ricemath-roots-capi
    R CMD INSTALL r
    Rscript -e 'testthat::test_dir("r/tests/testthat")'

The tests read `tests/fixtures/problems.tsv`. Set `RICEMATH_ROOTS_INCLUDE` and
`RICEMATH_ROOTS_LIBDIR` if the header or the library is not in the default place.
`tools/gate.sh` runs these steps.
