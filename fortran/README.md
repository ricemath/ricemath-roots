# Fortran binding

**Languages:** [Rust](https://github.com/ricemath/ricemath-roots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-roots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-roots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-roots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-roots/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-roots/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-roots/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-roots/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-roots/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-roots/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-roots/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-roots/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-roots/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-roots/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-roots/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-roots/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-roots/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-roots/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-roots/blob/main/blood/README.md)

This folder holds a Fortran module, `ricemath_roots`, that calls the C library of `capi/`. It uses
`iso_c_binding`. It is written from the header `capi/include/ricemath_roots.h` and from this repository only.

## Example

A complete program. It uses the module, calls two solvers, prints the roots and reads one error. Save it as `roots_demo.f90`:

```fortran
program roots_demo
  use, intrinsic :: iso_c_binding
  use ricemath_roots
  implicit none
  type(rm_roots_options) :: opt
  type(rm_roots_result) :: res
  integer(c_int32_t) :: st
  st = rm_roots_options_default(opt)
  st = rm_roots_brent(c_funloc(f), c_null_ptr, 0.0_c_double, 2.0_c_double, opt, res)
  print '(a,f12.8,a,i0)', 'brent root:       ', res%root, '  iterations: ', res%iterations
  st = rm_roots_chandrupatla(c_funloc(f), c_null_ptr, 0.0_c_double, 2.0_c_double, opt, res)
  print '(a,f12.8,a,i0)', 'chandrupatla root: ', res%root, '  iterations: ', res%iterations
  st = rm_roots_brent(c_funloc(g), c_null_ptr, 0.0_c_double, 2.0_c_double, opt, res)
  if (st /= RM_ROOTS_OK) print '(2a)', 'error: ', rm_status_name(st)
contains
  function f(x, ctx) bind(C) result(y)
    real(c_double), value :: x
    type(c_ptr), value :: ctx
    real(c_double) :: y
    y = x*x - 2.0_c_double
  end function
  function g(x, ctx) bind(C) result(y)
    real(c_double), value :: x
    type(c_ptr), value :: ctx
    real(c_double) :: y
    y = x*x + 1.0_c_double
  end function
end program roots_demo
```

Build the C library, then compile and run the program from this folder:

```sh
cargo build --release -p ricemath-roots-capi
gfortran -std=f2018 -I. -J. src/ricemath_roots.f90 roots_demo.f90 -o roots_demo -L../target/release -lricemath_roots_capi -lpthread -ldl -lm
LD_LIBRARY_PATH=../target/release ./roots_demo
```

The output is:

```text
brent root:         1.41421356  iterations: 16
chandrupatla root:   1.41421356  iterations: 7
error: no_sign_change
```

The function `g` has no sign change on `[0, 2]`, so `rm_roots_brent` returns `RM_ROOTS_NO_SIGN_CHANGE`, and `rm_status_name` gives its name.

## How to use it

A callback is a Fortran function with `bind(C)`. It takes `x` by value and a `type(c_ptr)` context, and
returns a `real(c_double)`. Pass it with `c_funloc`. Example:

    st = rm_roots_options_default(opt)
    st = rm_roots_brent(c_funloc(my_f), c_null_ptr, 0.0_c_double, 2.0_c_double, opt, res)
    if (st /= RM_ROOTS_OK) print *, rm_status_name(st)

## Find a root of one equation

Each function below is a `bind(C)` interface of the module `ricemath_roots`. The status code is the function result. Names are in the order of `docs/pages/functions.md`.

### rm_roots_bisect

**In plain words:** Finds a root by cutting the interval in half again and again. Use it when you want the simplest and most certain method. It is slow, but it always works on a valid bracket.

**Call:** `st = rm_roots_bisect(f, ctx, a, b, options, out)`

**Inputs:**
- `f`: your function, a `bind(C)` function that takes `x` (unit U) by value and a `type(c_ptr)` context, and returns `real(c_double)` (unit V). It must return a finite number. Pass it with `c_funloc`.
- `ctx`: a `type(c_ptr)` that goes to `f` (use `c_null_ptr` for none).
- `a` and `b`: the two ends of the interval (unit U), `real(c_double)` by value. Both are finite. You can give them in any order.
- `options`: a `type(rm_roots_options)`; fill it with `rm_roots_options_default`. `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

**Result:** The function value is the status (`integer(c_int32_t)`). `out`, a `type(rm_roots_result)`, holds the root (unit U), the function value there (unit V), the final interval `lo` and `hi`, `iterations`, `evaluations` and `stop`.

**Errors:** `RM_ROOTS_NO_SIGN_CHANGE` when `f(a)` and `f(b)` have the same sign and neither is 0; `RM_ROOTS_INVALID_INPUT` for an end or an option that is not valid; `RM_ROOTS_ITERATION_LIMIT` when `max_iter` is used first. The `_detail` form also fills a `rm_roots_error` record. Each function has an `_f32` twin with `real(c_float)` data.


### rm_roots_brent

**In plain words:** Finds a root in an interval quickly and safely. Use it as your first choice when you have a bracket and no derivative.

**Call:** `st = rm_roots_brent(f, ctx, a, b, options, out)`

**Inputs:**
- `f`: your function, a `bind(C)` function that takes `x` (unit U) by value and a `type(c_ptr)` context, and returns `real(c_double)` (unit V). It must return a finite number. Pass it with `c_funloc`.
- `ctx`: a `type(c_ptr)` that goes to `f` (use `c_null_ptr` for none).
- `a` and `b`: the two ends of the interval (unit U), `real(c_double)` by value. Both are finite. You can give them in any order.
- `options`: a `type(rm_roots_options)`; fill it with `rm_roots_options_default`. `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

**Result:** The function value is the status (`integer(c_int32_t)`). `out`, a `type(rm_roots_result)`, holds the root (unit U), the function value there (unit V), the final interval `lo` and `hi`, `iterations`, `evaluations` and `stop`.

**Errors:** `RM_ROOTS_NO_SIGN_CHANGE` when `f(a)` and `f(b)` have the same sign and neither is 0; `RM_ROOTS_INVALID_INPUT` for an end or an option that is not valid; `RM_ROOTS_ITERATION_LIMIT` when `max_iter` is used first. The `_detail` form also fills a `rm_roots_error` record. Each function has an `_f32` twin with `real(c_float)` data.


### rm_roots_toms748

**In plain words:** Finds a root in an interval with few calls of your function. Use it when each call is slow or costly.

**Call:** `st = rm_roots_toms748(f, ctx, a, b, options, out)`

**Inputs:**
- `f`: your function, a `bind(C)` function that takes `x` (unit U) by value and a `type(c_ptr)` context, and returns `real(c_double)` (unit V). It must return a finite number. Pass it with `c_funloc`.
- `ctx`: a `type(c_ptr)` that goes to `f` (use `c_null_ptr` for none).
- `a` and `b`: the two ends of the interval (unit U), `real(c_double)` by value. Both are finite. You can give them in any order.
- `options`: a `type(rm_roots_options)`; fill it with `rm_roots_options_default`. `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

**Result:** The function value is the status (`integer(c_int32_t)`). `out`, a `type(rm_roots_result)`, holds the root (unit U), the function value there (unit V), the final interval `lo` and `hi`, `iterations`, `evaluations` and `stop`.

**Errors:** `RM_ROOTS_NO_SIGN_CHANGE` when `f(a)` and `f(b)` have the same sign and neither is 0; `RM_ROOTS_INVALID_INPUT` for an end or an option that is not valid; `RM_ROOTS_ITERATION_LIMIT` when `max_iter` is used first. The `_detail` form also fills a `rm_roots_error` record. Each function has an `_f32` twin with `real(c_float)` data.


### rm_roots_chandrupatla

**In plain words:** Finds a root in an interval with a good mix of speed and safety. Use it when you want a method that is quick on smooth functions and still safe on hard ones.

**Call:** `st = rm_roots_chandrupatla(f, ctx, a, b, options, out)`

**Inputs:**
- `f`: your function, a `bind(C)` function that takes `x` (unit U) by value and a `type(c_ptr)` context, and returns `real(c_double)` (unit V). It must return a finite number. Pass it with `c_funloc`.
- `ctx`: a `type(c_ptr)` that goes to `f` (use `c_null_ptr` for none).
- `a` and `b`: the two ends of the interval (unit U), `real(c_double)` by value. Both are finite. You can give them in any order.
- `options`: a `type(rm_roots_options)`; fill it with `rm_roots_options_default`. `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

**Result:** The function value is the status (`integer(c_int32_t)`). `out`, a `type(rm_roots_result)`, holds the root (unit U), the function value there (unit V), the final interval `lo` and `hi`, `iterations`, `evaluations` and `stop`.

**Errors:** `RM_ROOTS_NO_SIGN_CHANGE` when `f(a)` and `f(b)` have the same sign and neither is 0; `RM_ROOTS_INVALID_INPUT` for an end or an option that is not valid; `RM_ROOTS_ITERATION_LIMIT` when `max_iter` is used first. The `_detail` form also fills a `rm_roots_error` record. Each function has an `_f32` twin with `real(c_float)` data.


### rm_roots_itp

**In plain words:** Finds a root in an interval and bounds the work that it needs. Use it when you want a fast method with a firm limit on the number of steps.

**Call:** `st = rm_roots_itp(f, ctx, a, b, options, out)`

**Inputs:**
- `f`: your function, a `bind(C)` function that takes `x` (unit U) by value and a `type(c_ptr)` context, and returns `real(c_double)` (unit V). It must return a finite number. Pass it with `c_funloc`.
- `ctx`: a `type(c_ptr)` that goes to `f` (use `c_null_ptr` for none).
- `a` and `b`: the two ends of the interval (unit U), `real(c_double)` by value. Both are finite. You can give them in any order.
- `options`: a `type(rm_roots_options)`; fill it with `rm_roots_options_default`. `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

**Result:** The function value is the status (`integer(c_int32_t)`). `out`, a `type(rm_roots_result)`, holds the root (unit U), the function value there (unit V), the final interval `lo` and `hi`, `iterations`, `evaluations` and `stop`.

**Errors:** `RM_ROOTS_NO_SIGN_CHANGE` when `f(a)` and `f(b)` have the same sign and neither is 0; `RM_ROOTS_INVALID_INPUT` for an end or an option that is not valid; `RM_ROOTS_ITERATION_LIMIT` when `max_iter` is used first. The `_detail` form also fills a `rm_roots_error` record. Each function has an `_f32` twin with `real(c_float)` data.


### rm_roots_ridders

**In plain words:** Finds a root in an interval with a smooth, steady search. Use it when the function is smooth and you want a simple method that is faster than halving.

**Call:** `st = rm_roots_ridders(f, ctx, a, b, options, out)`

**Inputs:**
- `f`: your function, a `bind(C)` function that takes `x` (unit U) by value and a `type(c_ptr)` context, and returns `real(c_double)` (unit V). It must return a finite number. Pass it with `c_funloc`.
- `ctx`: a `type(c_ptr)` that goes to `f` (use `c_null_ptr` for none).
- `a` and `b`: the two ends of the interval (unit U), `real(c_double)` by value. Both are finite. You can give them in any order.
- `options`: a `type(rm_roots_options)`; fill it with `rm_roots_options_default`. `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

**Result:** The function value is the status (`integer(c_int32_t)`). `out`, a `type(rm_roots_result)`, holds the root (unit U), the function value there (unit V), the final interval `lo` and `hi`, `iterations`, `evaluations` and `stop`.

**Errors:** `RM_ROOTS_NO_SIGN_CHANGE` when `f(a)` and `f(b)` have the same sign and neither is 0; `RM_ROOTS_INVALID_INPUT` for an end or an option that is not valid; `RM_ROOTS_ITERATION_LIMIT` when `max_iter` is used first. The `_detail` form also fills a `rm_roots_error` record. Each function has an `_f32` twin with `real(c_float)` data.


Example for this group (the root of `x*x - 2` in `[0, 2]`, with `my_f` as in "How to use it"):

```fortran
st = rm_roots_options_default(opt)
st = rm_roots_brent(c_funloc(my_f), c_null_ptr, 0.0_c_double, 2.0_c_double, opt, res)
! st = RM_ROOTS_OK, res%root = 1.41421356...
```


### rm_roots_newton

**In plain words:** Finds a root when you can also give the slope of the function. Use it when the slope is easy to write and you have a good first guess.

**Call:** `st = rm_roots_newton(f, ctx, a, b, x0, options, out)`

**Inputs:**
- `f`: your function, a `bind(C)` subroutine that takes `x` (unit U) by value, a `type(c_ptr)` context, and `real(c_double)` outputs `value` and the slope `d1` (the slope has unit V per U). The value must be finite.
- `ctx`, `a`, `b` and `options`: as for `rm_roots_bisect`. `f` must change sign between `a` and `b`.
- `x0`: the first guess (unit U), `real(c_double)` by value. It is finite and inside the closed interval.

**Result:** The function value is the status (`integer(c_int32_t)`). `out`, a `type(rm_roots_result)`, holds the root (unit U), the function value there (unit V), the final interval `lo` and `hi`, `iterations`, `evaluations` and `stop`.

**Errors:** `RM_ROOTS_NO_SIGN_CHANGE` when `f(a)` and `f(b)` have the same sign and neither is 0; `RM_ROOTS_INVALID_INPUT` for an end, `x0` or an option that is not valid, or `x0` outside the interval; `RM_ROOTS_ITERATION_LIMIT` when `max_iter` is used first. The `_detail` form also fills a `rm_roots_error` record. Each function has an `_f32` twin with `real(c_float)` data.


### rm_roots_halley

**In plain words:** Finds a root when you can give the slope and the slope of the slope. Use it when both are easy to write and you want fewer steps.

**Call:** `st = rm_roots_halley(f, ctx, a, b, x0, options, out)`

**Inputs:**
- `f`: your function, a `bind(C)` subroutine that takes `x` (unit U) by value, a `type(c_ptr)` context, and `real(c_double)` outputs `value`, `d1` and `d2` (the slope has unit V per U, the second derivative V per U squared). The value must be finite.
- `ctx`, `a`, `b` and `options`: as for `rm_roots_bisect`. `f` must change sign between `a` and `b`.
- `x0`: the first guess (unit U), `real(c_double)` by value. It is finite and inside the closed interval.

**Result:** The function value is the status (`integer(c_int32_t)`). `out`, a `type(rm_roots_result)`, holds the root (unit U), the function value there (unit V), the final interval `lo` and `hi`, `iterations`, `evaluations` and `stop`.

**Errors:** `RM_ROOTS_NO_SIGN_CHANGE` when `f(a)` and `f(b)` have the same sign and neither is 0; `RM_ROOTS_INVALID_INPUT` for an end, `x0` or an option that is not valid, or `x0` outside the interval; `RM_ROOTS_ITERATION_LIMIT` when `max_iter` is used first. The `_detail` form also fills a `rm_roots_error` record. Each function has an `_f32` twin with `real(c_float)` data.


### rm_roots_expand_bracket

**In plain words:** Looks for an interval with a sign change when you only know a place to start. It makes the interval wider again and again, around the same centre. Use it before `brent` or `bisect`.

**Call:** `st = rm_roots_expand_bracket(f, ctx, a, b, factor, max_steps, out)`

**Inputs:**
- `f`, `ctx`, `a` and `b`: as for `rm_roots_bisect`. `a` and `b` are the start interval.
- `factor`: how much the width grows at each step (`real(c_double)`, dimensionless, finite, greater than 1).
- `max_steps`: the largest number of widening steps (`integer(c_int32_t)`, can be 0).

**Result:** The status is the function result. `out`, a `type(rm_roots_bracket)`, holds `lo` and `hi` (unit U), `f_lo` and `f_hi` (unit V) and `evaluations`.

**Errors:** `RM_ROOTS_INVALID_INPUT` when `factor` is not finite or not greater than 1, or an end is not finite; `RM_ROOTS_NO_SIGN_CHANGE` when no sign change appears within `max_steps`. The `_detail` and `_f32` forms exist.


### rm_roots_solve_system

**In plain words:** Finds the point where several equations are all zero at the same time. Use it when you have a few unknowns and no formula for the slopes.

**Call:** `st = rm_roots_solve_system(f, ctx, n, x, fx, options, work, work_len, out, detail)`

**Inputs:**
- `f`: your function, a `bind(C)` function `integer(c_int32_t) function f(x, out, ctx)` with `real(c_double) :: x(*)` and `out(*)`. It writes the `n` residuals (unit V) and returns 0, or non-zero when the point is not allowed.
- `ctx`: a `type(c_ptr)` that goes to `f`.
- `n`: the number of unknowns, from 1 to `RM_ROOTS_MAX_UNKNOWNS` (50).
- `x`: the first guess (unit U), `n` finite numbers. It receives the result. `fx` receives the residuals (unit V).
- `options`: a `type(rm_roots_system_options)`; fill it with `rm_roots_system_options_default`. `f_tol` and `x_tol` are finite and at least 0; `max_evals` is at least 1.
- `work`, `work_len`: memory of at least `rm_roots_system_work_len(n)` values.
- `out`, `detail`: a `type(rm_roots_system_result)` and a `type(rm_roots_error)`.

**Result:** The status is the function result. `x` is the root, `fx` the residual there, and `out` holds `residual`, `condition`, `iterations`, `evaluations`, `jacobian_evaluations` and `stop`.

**Errors:** `RM_ROOTS_INVALID_INPUT` when `n` is 0 or above 50, `work` is too short, the start point is not finite or an option is not valid; a callback that refuses the point or returns NaN gives an error status, and `detail` holds the reason. `RM_ROOTS_ITERATION_LIMIT` when `max_evals` is used first. Each function has an `_f32` twin.


### rm_roots_solve_system_with_jacobian

**In plain words:** The same as solve_system, for the case that you can write the slopes of all equations.

**Call:** `st = rm_roots_solve_system_with_jacobian(f, jac, ctx, n, x, fx, options, work, work_len, out, detail)`

**Inputs:**
- `f`: your function, a `bind(C)` function `integer(c_int32_t) function f(x, out, ctx)` with `real(c_double) :: x(*)` and `out(*)`. It writes the `n` residuals (unit V) and returns 0, or non-zero when the point is not allowed.
- `jac`: your slope function, with the same form as `f`; it fills the row-major `n * n` values with `out(i*n + j + 1)` = the slope of equation `i` with respect to unknown `j` (unit V per U).
- `ctx`: a `type(c_ptr)` that goes to `f`.
- `n`: the number of unknowns, from 1 to `RM_ROOTS_MAX_UNKNOWNS` (50).
- `x`: the first guess (unit U), `n` finite numbers. It receives the result. `fx` receives the residuals (unit V).
- `options`: a `type(rm_roots_system_options)`; fill it with `rm_roots_system_options_default`. `f_tol` and `x_tol` are finite and at least 0; `max_evals` is at least 1.
- `work`, `work_len`: memory of at least `rm_roots_system_work_len(n)` values.
- `out`, `detail`: a `type(rm_roots_system_result)` and a `type(rm_roots_error)`.

**Result:** As for `rm_roots_solve_system`. The status is the function result. `x` is the root, `fx` the residual there, and `out` holds `residual`, `condition`, `iterations`, `evaluations`, `jacobian_evaluations` and `stop`.

**Errors:** `RM_ROOTS_INVALID_INPUT` when `n` is 0 or above 50, `work` is too short, the start point is not finite or an option is not valid; a callback that refuses the point or returns NaN gives an error status, and `detail` holds the reason. `RM_ROOTS_ITERATION_LIMIT` when `max_evals` is used first. Each function has an `_f32` twin.


Example for the two system functions (the point where `x^2 + y^2 = 4` and `x y = 1`, from `(2, 0.5)`):

```fortran
st = rm_roots_system_options_default(sopt)
st = rm_roots_solve_system(c_funloc(my_sys), c_null_ptr, 2_c_int32_t, x, fx, sopt, &
                           work, size(work, kind=c_int32_t), sres, d)
! st = RM_ROOTS_OK, x = [1.93185..., 0.51763...]
```

Not in this language: `attach_derivative`.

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
holds the reason. The limit gives `RM_ROOTS_ITERATION_LIMIT`. The test replays the polynomial reference file of `tests/` with the tolerance of the Rust test.

## Errors

A bad bracket does not stop the program. The call returns a status, for example
`RM_ROOTS_NO_SIGN_CHANGE`. The `_detail` functions also fill a `rm_roots_error` record.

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

## Release notes

### Fortran 0.1.0

- First release: the module, the solvers, the polynomial routines, the system solvers, and tests over the C library.

## Technical notes

### What is here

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

### Build and test

1. Build the C library: `cargo build --release -p ricemath-roots-capi`.
2. Run `fortran/run_tests.sh`. It needs `gfortran` and `fpm`. They can be on `PATH` or in
   `$HOME/.local/rlang/bin`.

`tools/gate.sh` runs the same steps.

### Limits

The callback context is passed as a raw C pointer; the caller keeps it alive during the call. Calls on
separate data can run at the same time.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
