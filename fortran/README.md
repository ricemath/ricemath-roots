# Fortran binding

This folder holds a Fortran module, `ricemath_roots`, that calls the C library of `capi/`. It uses
`iso_c_binding`. It is written from the header `capi/include/ricemath_roots.h` and from this repository only.

## What is here

- `fpm.toml`: the package file for the Fortran package manager (fpm).
- `src/ricemath_roots.f90`: the module. Each C function has a `bind(C)` interface with the same name.
  The status code is the function result. The option, result, bracket and error records are
  `bind(C)` types with the same fields as the C structs. `rm_status_name` and `rm_version` give
  Fortran strings.
- `test/check.f90`: the test. It calls every function of the header. It replays
  `../tests/fixtures/problems.tsv` and `problems_f32.tsv` through all eight solvers, with and without
  `_detail` (Newton and Halley run on the families that have derivatives in `test/catalog.f90`). It uses
  the oracle distance rule of `go/replay_test.go`. It also checks bracket expansion, the defaults, the
  status names, and the error statuses, including a bracket with no sign change for every solver.
- `test/sturm.f90`: the test of the real root count and isolation routines. It replays
  `../tests/fixtures_sturm/sturm.tsv` (read in place): the count, the count in three intervals and the
  refined roots (1e-6 relative). A row may give status 8 (`Overflow`); at least 80 rows must be exact.
  It also checks a degree 32 input and an empty input (status 3).
- `run_tests.sh`: builds and runs the test against `target/release/libricemath_roots_capi.a`.

## How to use it

A callback is a Fortran function with `bind(C)`. It takes `x` by value and a `type(c_ptr)` context, and
returns a `real(c_double)`. Pass it with `c_funloc`. Example:

    st = rm_roots_options_default(opt)
    st = rm_roots_brent(c_funloc(my_f), c_null_ptr, 0.0_c_double, 2.0_c_double, opt, res)
    if (st /= RM_ROOTS_OK) print *, rm_status_name(st)

## Polynomial roots

These functions find all roots of a polynomial with real coefficients, real or complex. Give the
coefficients with the constant term first. The roots come back as two arrays, `re` and `im`, of
`count - 1` values. Each function has an `_f32` twin. Plain call:

    n = 2_c_size_t                          ! degree
    allocate (work(rm_roots_polynomial_work_len(n)))
    st = rm_roots_polynomial([-2.0_c_double, 0.0_c_double, 1.0_c_double], 3_c_size_t, re, im, &
                             work, size(work, kind=c_size_t), 100_c_int32_t, sweeps, detail)

- `rm_roots_quadratic(a, b, c, re, im, detail)`: roots of `a x^2 + b x + c`; `re` and `im` have 2 values.
- `rm_roots_cubic(a, b, c, d, re, im, detail)`: roots of `a x^3 + b x^2 + c x + d`; 3 values.
- `rm_roots_polynomial(coefficients, count, re, im, work, work_len, max_iter, sweeps, detail)`: all
  roots; `work` has at least `rm_roots_polynomial_work_len(count - 1)` values.
- `rm_roots_polynomial_errors(coefficients, count, re, im, errors, detail)`: a distance bound for
  each root.
- `rm_roots_polynomial_work_len(degree)`: the length of `work`.

A zero leading coefficient or a value that is not finite gives `RM_ROOTS_INVALID_INPUT`, and `detail`
holds the reason. The limit gives `RM_ROOTS_ITERATION_LIMIT`. The test replays
`../tests/fixtures_polynomial/polynomial_roots.tsv` with the tolerance of the Rust test.

## Errors

A bad bracket does not stop the program. The call returns a status, for example
`RM_ROOTS_NO_SIGN_CHANGE`. The `_detail` functions also fill a `rm_roots_error` record.

## Build and test

1. Build the C library: `cargo build --release -p ricemath-roots-capi`.
2. Run `fortran/run_tests.sh`. It needs `gfortran` and `fpm`. They can be on `PATH` or in
   `$HOME/.local/rlang/bin`.

`tools/gate.sh` runs the same steps.

## Limits

The callback context is passed as a raw C pointer; the caller keeps it alive during the call. Calls on
separate data can run at the same time.

## Real root count and isolation

Twelve routines, with `integer(c_int64_t)` coefficient arrays (constant term first, degree at most 30):
`rm_roots_count_real_roots`, `_count_positive_roots`, `_count_negative_roots`, `_has_multiple_root`,
`_sign_changes`, `_root_bound`, `_count_real_roots_rational`, `_count_real_roots_in`,
`_count_real_roots_in_rational`, `_isolate_real_roots`, `_refine_real_roots` and `_real_roots`.
The status is the function result; status 8 is `Overflow`. Intervals are an array of pairs of doubles
(`lo`, `hi`], and refined roots are `rm_roots_refined` records. Example:

```fortran
integer(c_int64_t) :: c(4) = [1_c_int64_t, -3_c_int64_t, 0_c_int64_t, 1_c_int64_t]
integer(c_int32_t) :: n
type(rm_roots_error) :: d
st = rm_roots_count_real_roots(c, 4_c_size_t, n, d)   ! n = 3
```

`sturm_sequence` and `square_free_part` are not offered: their results are 128-bit integers, which the C
ABI does not carry.
