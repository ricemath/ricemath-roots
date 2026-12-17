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
- `run_tests.sh`: builds and runs the test against `target/release/libricemath_roots_capi.a`.

## How to use it

A callback is a Fortran function with `bind(C)`. It takes `x` by value and a `type(c_ptr)` context, and
returns a `real(c_double)`. Pass it with `c_funloc`. Example:

    st = rm_roots_options_default(opt)
    st = rm_roots_brent(c_funloc(my_f), c_null_ptr, 0.0_c_double, 2.0_c_double, opt, res)
    if (st /= RM_ROOTS_OK) print *, rm_status_name(st)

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
