# ricemath-roots, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-roots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-roots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-roots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-roots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-roots/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-roots/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-roots/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-roots/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-roots/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-roots/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-roots/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-roots/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-roots/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-roots/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-roots/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-roots/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-roots/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-roots/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-roots/blob/main/blood/README.md)

Many problems ask this question: for which input does a calculation give zero? This library answers it. The answer is called a root. For example, you know the balance of a loan after 12 months, and you want the interest rate that makes the balance zero. You write the calculation as a function. You give the library an interval where the answer must be. It returns the number that you want. Engineers, scientists and programmers use it.

In MATLAB and Octave, all functions are in the package `ricemath.roots`. The package is in the repository. It is not in a package registry. You build it from a checkout.

## Install

You need a checkout of the repository, a Rust toolchain (`cargo`) and a C compiler.

- **Octave 8 or later, on Linux:** build the Rust C library, then build the MEX file (a compiled file that MATLAB and Octave can load) with `mkoctfile`. Run this from the repository root:

```sh
cargo build --release -p ricemath-roots-capi
mkdir -p target/matlab
mkoctfile --mex -Icapi/include -Imatlab/src matlab/src/mex_core.c matlab/generated/ricemath_roots_mex.c target/release/libricemath_roots_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_roots_mex.mex
```

- **Import line for Octave.** Use absolute paths, because `run` changes the folder:

```octave
addpath(fullfile(pwd(), 'matlab'), fullfile(pwd(), 'target/matlab'));
```

- **Octave package (optional).** Build and install a binary package:

```octave
addpath(fullfile(pwd(), 'matlab/pkg'));
out_dir = tempname();
archive = build_pkg(out_dir, fullfile(pwd(), 'target/matlab/ricemath_roots_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-roots');
```

  `out_dir` must be a new folder outside the repository. The file is `ricemath-roots-0.2.0.tar.gz`. Build it again for each platform and each Octave version. To remove it, run `pkg uninstall -local ricemath-roots`.

- **MATLAB, on Linux.** Build the same C library first. Then run this at the MATLAB prompt, from the repository root:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', ...
    'matlab/src/mex_core.c', 'matlab/generated/ricemath_roots_mex.c', ...
    'target/release/libricemath_roots_capi.a', '-ldl', '-lpthread', '-lm', ...
    '-outdir', 'target/matlab', '-output', 'ricemath_roots_mex');
addpath(fullfile(pwd, 'matlab'), fullfile(pwd, 'target/matlab'));
```

- **Supported:** Octave 8 or later and MATLAB R2018a or later, on Linux. The tests run on Octave only. The MATLAB `mex` build was not run by the project tests, because no MATLAB licence is available. On macOS and Windows, change the library names and the link flags (see [the C guide](https://github.com/ricemath/ricemath-roots/blob/main/docs/c-api.md)).

After this, call each function with the prefix `ricemath.roots.`, for example `ricemath.roots.brent(f, 0, 2)`.

## Quick start

The first program finds the root of `x^2 - 2` with three methods, widens an interval, and then shows an error. The second part of the program shows what happens when the interval has no sign change. The program is [matlab/examples/example.m](https://github.com/ricemath/ricemath-roots/blob/main/matlab/examples/example.m).

```matlab
% EXAMPLE Solve a bracketed equation and inspect an error.
% Run after adding matlab/ and the built MEX directory to the path.
% Copyright (c) 2026 Kevin J. Rice
f = @(x) x.^2 - 2;
r = ricemath.roots.bisect(f, 0, 2);
fprintf('bisect: root=%.12g evaluations=%d stop=%s\n', r.root, r.evaluations, r.stop);
r = ricemath.roots.brent(f, 0, 2);
fprintf('brent: root=%.12g evaluations=%d stop=%s\n', r.root, r.evaluations, r.stop);
r = ricemath.roots.newton(@(x) deal(x.^2 - 2, 2 * x), 0, 2, 1);
fprintf('newton: root=%.12g evaluations=%d stop=%s\n', r.root, r.evaluations, r.stop);
b = ricemath.roots.expand_bracket(f, 0, 1, 2, 8);
fprintf('expand_bracket: lo=%.12g hi=%.12g evaluations=%d\n', b.lo, b.hi, b.evaluations);
[r, err] = ricemath.roots.brent(@(x) x.^2 + 1, -1, 1);
fprintf('brent: status=%d (%s) f(lo)=%.12g f(hi)=%.12g\n', ...
        err.status, err.status_name, err.f_lo, err.f_hi);
```

This is the printed output:

<!-- expected output of matlab/examples/example.m -->
```text
bisect: root=1.41421356237 evaluations=42 stop=tolerance
brent: root=1.41421356237 evaluations=18 stop=tolerance
newton: root=1.41421356237 evaluations=38 stop=tolerance
expand_bracket: lo=-0.5 hi=1.5 evaluations=4
brent: status=1 (no_sign_change) f(lo)=2 f(hi)=2
```

## Functions

| Function | What it does | Call |
|---|---|---|
| [`bisect`](#bisect) | Cuts the interval in half again and again | `r = ricemath.roots.bisect(f, a, b, opts)` |
| [`brent`](#brent) | Fast and safe first choice | `r = ricemath.roots.brent(f, a, b, opts)` |
| [`toms748`](#toms748) | Few calls of your function | `r = ricemath.roots.toms748(f, a, b, opts)` |
| [`chandrupatla`](#chandrupatla) | Quick on smooth functions, safe on hard ones | `r = ricemath.roots.chandrupatla(f, a, b, opts)` |
| [`itp`](#itp) | Firm limit on the number of steps | `r = ricemath.roots.itp(f, a, b, opts)` |
| [`ridders`](#ridders) | Smooth, steady search | `r = ricemath.roots.ridders(f, a, b, opts)` |
| [`newton`](#newton) | Uses the slope | `r = ricemath.roots.newton(f, a, b, x_start, opts)` |
| [`halley`](#halley) | Uses the slope and the slope of the slope | `r = ricemath.roots.halley(f, a, b, x_start, opts)` |
| [`expand_bracket`](#expand_bracket) | Looks for an interval with a sign change | `b = ricemath.roots.expand_bracket(f, a, b, factor, max_steps)` |
| [`default_options`](#default_options) | The standard settings | `o = ricemath.roots.default_options()` |
| [`version`](#version) | The version of the core library | `v = ricemath.roots.version()` |

| [`solve_system`](#solve_system) | Solves a system of equations without a Jacobian | `[x, fx, info] = ricemath.roots.solve_system(f, x0, opts)` |
| [`solve_system_with_jacobian`](#solve_system_with_jacobian) | Solves a system of equations with the slopes | `[x, fx, info] = ricemath.roots.solve_system_with_jacobian(f, jac, x0, opts)` |

The `_f32` twins of the C library are not in this language: MATLAB and Octave use doubles only.

### `solve_system`

- **In plain words:** Finds a point where all equations are 0, for 1 to 50 equations in as many unknowns.
- **Call:** `[x, fx, info] = ricemath.roots.solve_system(f, x0)` or `ricemath.roots.solve_system(f, x0, opts)`.
- **Inputs:** `f`, a function handle that takes a column vector of `n` values and returns a real column of `n` values. `x0`, a real column vector of `n` start values. `opts`, optional, a struct with `f_tol`, `x_tol` and `max_evals`; without it the system defaults are used.
- **Result:** `x`, the solution; `fx`, the residual vector; `info`, a struct with the stop reason (`info.stop`) and the counts.
- **Errors:** `ricemath:roots:invalid_input` for a non-handle `f`, a bad start vector or bad options; an error from `f` is rethrown; `ricemath:roots:<status>` when the solver stops without a root.
- **Example:** `[x, fx] = ricemath.roots.solve_system(@(v) [v(1)^2 + v(2)^2 - 4; v(1)*v(2) - 1], [2; 0])`.
- **Method:** Powell dogleg with Broyden updates.

### `solve_system_with_jacobian`

- **In plain words:** The same as `solve_system`, for the case that you can give the slopes of all equations.
- **Call:** `[x, fx, info] = ricemath.roots.solve_system_with_jacobian(f, jac, x0, opts)`.
- **Inputs:** `f` and `x0` as for `solve_system`. `jac`, a function handle that returns the `n`-by-`n` matrix of slopes at `x`.
- **Result:** As for `solve_system`.
- **Errors:** As for `solve_system`; `jac` must return a real `n`-by-`n` matrix, or the call fails with `ricemath:roots:callback_result`.
- **Method:** Powell dogleg with the given slopes.

Not in this language: attach_derivative

The argument `opts` is optional in each solver. The words U and V mean the unit of the input `x` and the unit of the output `f(x)`. The library does not check units.

All eight solvers return a struct with these fields:

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `root` | `double` or `single` | U | The root |
| `value` | `double` or `single` | V | The function value at the root |
| `lo`, `hi` | `double` or `single` | U | The ends of the final interval |
| `iterations` | `uint32` | count | The number of rounds of the search |
| `evaluations` | `uint32` | count | The number of calls of your function |
| `stop` | char | none | `exact_zero` (the function was 0), `tolerance` (the interval is narrow enough) or `no_progress` (the two ends are next to each other in floating point) |

Your function `f` takes a real scalar `x` and returns a real scalar. For `newton`, it returns `[value, d1]`. For `halley`, it returns `[value, d1, d2]`. Use `deal` in an anonymous function, as in the Quick start.

The settings in `opts` are the struct fields `xtol`, `rtol` and `max_iter`. Both tolerances are finite and at least 0. `max_iter` is at least 1 and fits in `uint32`. The search stops when the interval width is at most `xtol + rtol * abs(root)`.

### `bisect`

- **In plain words:** Finds a root by cutting the interval in half again and again. Use it when you want the simplest and most certain method. It is slow, but it always works on a valid bracket.

- **Call:** `r = ricemath.roots.bisect(f, a, b, opts)`. It has one output only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | function handle | U to V | Your function | Returns a finite real scalar |
  | `a`, `b` | `double` or `single` scalar | U | The ends of the interval | Finite; any order; same class |
  | `opts` | struct | none | The settings | Optional; see `default_options` |

- **Result:** The struct with the fields above. `root` has unit U and `value` has unit V.
- **Errors:** The call throws. The error identifier is `ricemath:roots:<status_name>`. Use `try ... catch err`, and read `err.identifier`. `no_sign_change`: `f(a)` and `f(b)` have the same sign and neither is 0; give an interval with a sign change. `non_finite_value`: `f` returned NaN or infinity; change the interval or the function. `invalid_input`: an end or a setting is not valid; correct it. `iteration_limit`: the search used `max_iter` rounds; raise `max_iter` or the tolerance.
- **Example:** `r = ricemath.roots.bisect(@(x) x.^2 - 2, 0, 2)` gives `r.root` = 1.41421356237 (printed with `%.12g`), `r.evaluations` = 42 and `r.stop` = `tolerance`, as the Quick start shows.
- **Method:** Bisection: it halves the interval and keeps the half with the sign change.

### `brent`

- **In plain words:** Finds a root in an interval quickly and safely. Use it as your first choice when you have a bracket and no derivative.

- **Call:** `r = ricemath.roots.brent(f, a, b, opts)` or `[r, err] = ricemath.roots.brent(f, a, b, opts)`.
- **Inputs:** The same as `bisect`.
- **Result:** The struct with the fields above. With two outputs on success, `err` is `[]`. On a failure of the core, `r` is `[]` and `err` is a struct.
- **Errors:** With one output, the call throws `ricemath:roots:<status_name>`. With two outputs, you get `err` with the fields `status`, `status_name` and `message`, plus the fields in the table in the section Errors. The causes and the corrections are the same as for `bisect`.
- **Example:** `[r, err] = ricemath.roots.brent(@(x) x.^2 + 1, -1, 1)` gives `r = []` and `err.status_name` = `no_sign_change`, with `err.f_lo` = 2 and `err.f_hi` = 2. The Quick start shows this line.
- **Method:** Brent's method: it uses interpolation and falls back to halving when the interpolation is poor.

### `toms748`

- **In plain words:** Finds a root in an interval with few calls of your function. Use it when each call is slow or costly.

- **Call:** `r = ricemath.roots.toms748(f, a, b, opts)` or `[r, err] = ricemath.roots.toms748(f, a, b, opts)`.
- **Inputs:** The same as `bisect`.
- **Result:** The same as `brent`.
- **Errors:** The same as `brent`.
- **Example:** `r = ricemath.roots.toms748(@(x) x.^2 - 2, 0, 2)` finds the same root as the Quick start. Run it to see the number of evaluations.
- **Method:** TOMS 748: it uses higher-order interpolation inside the bracket and keeps the bracket valid.

### `chandrupatla`

- **In plain words:** Finds a root in an interval with a good mix of speed and safety. Use it when you want a method that is quick on smooth functions and still safe on hard ones.

- **Call:** `r = ricemath.roots.chandrupatla(f, a, b, opts)` or `[r, err] = ricemath.roots.chandrupatla(f, a, b, opts)`.
- **Inputs:** The same as `bisect`.
- **Result:** The same as `brent`.
- **Errors:** The same as `brent`.
- **Example:** `r = ricemath.roots.chandrupatla(@(x) x.^2 - 2, 0, 2)` finds the same root as the Quick start. Run it to see the number of evaluations.
- **Method:** Chandrupatla's method: it uses quadratic interpolation and falls back to halving.

### `itp`

- **In plain words:** Finds a root in an interval and bounds the work that it needs. Use it when you want a fast method with a firm limit on the number of steps.

- **Call:** `r = ricemath.roots.itp(f, a, b, opts)` or `[r, err] = ricemath.roots.itp(f, a, b, opts)`.
- **Inputs:** The same as `bisect`.
- **Result:** The same as `brent`.
- **Errors:** The same as `brent`.
- **Example:** `r = ricemath.roots.itp(@(x) x.^2 - 2, 0, 2)` finds the same root as the Quick start. Run it to see the number of evaluations.
- **Method:** ITP (interpolate, truncate, project): it interpolates, then moves the guess toward the middle of the interval.

### `ridders`

- **In plain words:** Finds a root in an interval with a smooth, steady search. Use it when the function is smooth and you want a simple method that is faster than halving.

- **Call:** `r = ricemath.roots.ridders(f, a, b, opts)` or `[r, err] = ricemath.roots.ridders(f, a, b, opts)`.
- **Inputs:** The same as `bisect`.
- **Result:** The same as `brent`.
- **Errors:** The same as `brent`.
- **Example:** `r = ricemath.roots.ridders(@(x) x.^2 - 2, 0, 2)` finds the same root as the Quick start. Run it to see the number of evaluations.
- **Method:** Ridders' method: it uses exponential interpolation and keeps a bracket as a safeguard.

### `newton`

- **In plain words:** Finds a root when you can also give the slope of the function. Use it when the slope is easy to write and you have a good first guess.

- **Call:** `r = ricemath.roots.newton(f, a, b, x_start, opts)` or `[r, err] = ricemath.roots.newton(f, a, b, x_start, opts)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | function handle | U to V | Returns `[value, d1]` | `value` is finite; `d1` has unit V per U |
  | `a`, `b` | `double` or `single` scalar | U | The ends of the interval | Finite; `f` changes sign between them |
  | `x_start` | `double` or `single` scalar | U | The first guess | Finite; inside the closed interval |
  | `opts` | struct | none | The settings | Optional |

- **Result:** The struct with the fields above.
- **Errors:** The same as `bisect`. The error `invalid_input` also occurs when `x_start` is not finite or is outside the interval. A zero or infinite derivative is not an error: the search takes a bisection step.
- **Example:** `r = ricemath.roots.newton(@(x) deal(x.^2 - 2, 2 * x), 0, 2, 1)` gives `r.root` = 1.41421356237, `r.evaluations` = 38 and `r.stop` = `tolerance`, as the Quick start shows.
- **Method:** Newton's method: it follows the tangent line, and it uses bisection when a step is refused.

### `halley`

- **In plain words:** Finds a root when you can give the slope and the slope of the slope. Use it when both are easy to write and you want fewer steps.

- **Call:** `r = ricemath.roots.halley(f, a, b, x_start, opts)` or `[r, err] = ricemath.roots.halley(f, a, b, x_start, opts)`.
- **Inputs:** The same as `newton`, but `f` returns `[value, d1, d2]`. The second derivative `d2` has unit V per U squared.
- **Result:** The struct with the fields above.
- **Errors:** The same as `newton`.
- **Example:** `r = ricemath.roots.halley(@(x) deal(x.^2 - 2, 2 * x, 2), 0, 2, 1)` finds the same root as the Quick start. Run it to see the number of evaluations.
- **Method:** Halley's method: it uses the first and second derivatives for each step, and it uses bisection when a step is refused.

### `expand_bracket`

- **In plain words:** Looks for an interval with a sign change when you only know a place to start. It makes the interval wider again and again, around the same centre. Use it before `brent` or `bisect`.

- **Call:** `b = ricemath.roots.expand_bracket(f, a, b, factor, max_steps)` or `[b, err] = ricemath.roots.expand_bracket(f, a, b, factor, max_steps)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | function handle | U to V | Your function | Returns a finite real scalar |
  | `a`, `b` | `double` or `single` scalar | U | The start interval | Finite; any order |
  | `factor` | `double` or `single` scalar | none | How much the width grows at each step | Finite; greater than 1 |
  | `max_steps` | integer scalar | count | The largest number of widening steps | At least 0; fits in `uint32` |

- **Result:** A struct with `lo`, `hi` (unit U), `f_lo`, `f_hi` (unit V) and `evaluations` (`uint32`). Give `lo` and `hi` to a solver.
- **Errors:** The call throws `ricemath:roots:invalid_input` when `factor` is not finite or is not greater than 1, or when an end is not finite or overflows. It throws `ricemath:roots:non_finite_value` when `f` returns NaN or infinity. It throws `ricemath:roots:no_sign_change` when no zero and no sign change appear within `max_steps`. With two outputs, you get `err` instead of a throw. Use a larger `factor` or `max_steps`, or another start interval.
- **Example:** `b = ricemath.roots.expand_bracket(@(x) x.^2 - 2, 0, 1, 2, 8)` gives `b.lo` = -0.5, `b.hi` = 1.5 and `b.evaluations` = 4, as the Quick start shows.
- **Method:** Widening about a fixed centre: each step multiplies the width by `factor`.

### Real root count and isolation

These functions work on a polynomial with whole-number coefficients (constant term first, degree 30 at most). They have no unit for the coefficients. Roots and interval ends have the unit of x. All of them are in the package `ricemath.roots`.

- `count_real_roots`: the distinct real roots, as a whole number. The plain call comes first: `ricemath.roots.count_real_roots([1 -3 0 1])` gives `3`.
- `count_positive_roots`, `count_negative_roots` and `sign_changes`: whole numbers. Call them as `f(c)`.
- `has_multiple_root`: true when a root repeats. Call it as `has_multiple_root(c)`.
- `root_bound`: a number B so that every real root is in [-B, B]. Call it as `root_bound(c)`.
- `count_real_roots_rational`: the roots of num/den. Call it as `count_real_roots_rational(num, den)`.
- `count_real_roots_in`: the roots in (a, b]; a and b are `[numerator denominator]`. Call it as `count_real_roots_in(c, a, b)`.
- `count_real_roots_in_rational`: the same for num/den. Call it as `count_real_roots_in_rational(num, den, a, b)`.
- `isolate_real_roots`: a matrix with one row `[lo hi]` for each root, in increasing order. Call it as `isolate_real_roots(c)`.
- `refine_real_roots` and `real_roots`: a matrix with one row `[root width]` for each root. Call them as `refine_real_roots(c, intervals, tolerance)` and `real_roots(c)`.

Errors: the identifier `ricemath:roots:invalid_input` for an empty list, a degree above 30 or a value that is not whole; `ricemath:roots:overflow` when the exact arithmetic overflows (a count is never wrong).

```matlab
disp(ricemath.roots.count_real_roots([1 -3 0 1]))
```

```text
     3
```

Not in MATLAB and Octave: `sturm_sequence` and `square_free_part`. The C library does not export them, because their results are 128-bit integers.

### `quadratic_roots`

- **In plain words:** Finds both roots of a quadratic, real or complex.
- **Call:** `z = ricemath.roots.quadratic_roots(a, b, c)`. Give `single` numbers for single precision.
- **Inputs:** Three real scalars of one class: the coefficients of `a x^2 + b x + c`. `a` is not 0. The unit of the roots is the unit of `x`.
- **Result:** A 1x2 complex row of the same class.
- **Errors:** The call throws `ricemath:roots:invalid_input` when `a` is 0 or a value is not finite. The message holds the reason.
- **Example:** `z = ricemath.roots.quadratic_roots(1, 0, 1)` gives `z = [0 + 1i, 0 - 1i]` up to the order, so `sort(imag(z))` is `[-1 1]`.
- **Method:** The closed form, with care against cancellation.

### `cubic_roots`

- **In plain words:** Finds all three roots of a cubic, real or complex.
- **Call:** `z = ricemath.roots.cubic_roots(a, b, c, d)`.
- **Inputs:** Four real scalars of one class: the coefficients of `a x^3 + b x^2 + c x + d`. `a` is not 0.
- **Result:** A 1x3 complex row of the same class.
- **Errors:** `ricemath:roots:invalid_input` when `a` is 0 or a value is not finite.
- **Example:** `z = ricemath.roots.cubic_roots(1, 0, 0, -1)` gives the cube roots of 1; `max(real(z))` is 1.
- **Method:** A closed form with a Newton step to polish the roots.

### `polynomial_roots`

- **In plain words:** Finds all roots of a polynomial of any degree, real and complex, at the same time.
- **Call:** `[z, sweeps] = ricemath.roots.polynomial_roots(c)` or `ricemath.roots.polynomial_roots(c, max_iter)`.
- **Inputs:** `c`, a real vector with the constant term first (at least 2 values, the last is not 0). `max_iter`, a whole number of at least 1 (default 100).
- **Result:** A complex row of `numel(c) - 1` roots, and the number of sweeps.
- **Errors:** `ricemath:roots:invalid_input` for a NaN or infinite coefficient or a 0 leading coefficient; `ricemath:roots:iteration_limit` when `max_iter` sweeps are not enough.
- **Example:** `z = ricemath.roots.polynomial_roots([-2 0 1])` gives `sort(real(z))` = `[-1.4142 1.4142]`.
- **Method:** The Aberth-Ehrlich iteration.

### `polynomial_root_errors`

- **In plain words:** Gives, for each root, a bound for the distance to the nearest true root. Use it after `polynomial_roots`.
- **Call:** `b = ricemath.roots.polynomial_root_errors(c, z)`.
- **Inputs:** `c` as for `polynomial_roots`, and `z`, a vector of `numel(c) - 1` roots of the same class.
- **Result:** A real row with one bound for each root.
- **Errors:** `ricemath:roots:invalid_input` when the counts do not match or a value is not finite.
- **Example:** `b = ricemath.roots.polynomial_root_errors([-2 0 1], ricemath.roots.polynomial_roots([-2 0 1]))` gives two small positive numbers.
- **Method:** A bound from the value of the polynomial and the product of the distances to the other roots.

### `polynomial_roots_work_len`

- **In plain words:** Tells how much work memory the C library needs for a degree. The MATLAB functions allocate it for you; the function is here for completeness.
- **Call:** `n = ricemath.roots.polynomial_roots_work_len(degree)`.
- **Inputs:** `degree`, a whole number of at least 0.
- **Result:** A number of elements.
- **Errors:** `ricemath:roots:invalid_input` when `degree` is not a whole number.
- **Example:** `ricemath.roots.polynomial_roots_work_len(4)` gives 15.
- **Method:** A fixed formula.

### `default_options`

- **In plain words:** Gives you the standard settings. Use it when you have no special need. You can change one field after that.
- **Call:** `o = ricemath.roots.default_options()` or `o = ricemath.roots.default_options('single')`.
- **Inputs:** An optional char: `'double'` (the default) or `'single'`.
- **Result:** A struct with `xtol` = 2e-12 (unit U), `rtol` = 4 times `eps` of the class (no unit) and `max_iter` = 100.
- **Errors:** The call throws an error when the argument is not `'double'` or `'single'`. Give one of these two words.
- **Example:** `o = ricemath.roots.default_options(); o.max_iter = 200;` and then `ricemath.roots.brent(f, 0, 2, o)`.
- **Method:** It returns fixed values.

### `version`

- **In plain words:** Tells you which version of the core library the package uses. Use it to report a problem.
- **Call:** `v = ricemath.roots.version()`.
- **Inputs:** None.
- **Result:** A char row with the version of the core library.
- **Errors:** None.
- **Example:** `disp(ricemath.roots.version())` prints the version text.
- **Method:** It returns the version of the compiled core.

## Errors

A core failure uses the identifier `ricemath:roots:<status_name>`. With one output, the call throws. Catch it like this:

```matlab
try
    r = ricemath.roots.brent(@(x) x.^2 + 1, -1, 1);
catch err
    disp(err.identifier);
end
```

With two outputs, `[r, err] = ricemath.roots.brent(...)` returns `err = []` on success, or `r = []` and a struct on a core failure. All solvers have this form, except `bisect`, which has one output only. A callback that returns the wrong shape throws `ricemath:roots:callback_result`. A bad input to the package throws `ricemath:roots:invalid_input`. An error that your own function throws is thrown again with its own identifier.

The error struct has `status`, `status_name` and `message`, plus these fields:

| Status name | Code | Extra fields | Cause |
|---|---|---|---|
| `no_sign_change` | 1 | `lo, hi, f_lo, f_hi` | The function has the same sign at both ends |
| `non_finite_value` | 2 | `x, value` | Your function returned NaN or infinity |
| `invalid_input` | 3 | `reason` | An input or a setting is not valid |
| `iteration_limit` | 4 | `best, lo, hi, iterations, evaluations` | The search used `max_iter` rounds. The data is a partial estimate |
| `null_pointer`, `panic`, `unknown_error` | 5, 6, 7 | none | An internal fault. Report it |

## Number types

- Use `double` for f64 and `single` for f32. Give both ends and the start as the same class. The result numbers keep that class.
- With `single` ends, the function results are rounded to single. To compute in double and then round can give a different result from a computation in single only.
- Counts (`iterations`, `evaluations`) are `uint32`.
- The names have no `_f32` suffix.
- Your function is your own. Its math functions and the order of its operations can change the last bits of the root and the counts.
- The function must be continuous in the interval and have no pole. The caller must check this.
- Ctrl-C during a long call of your function is a known limit.

## Accuracy

The project compared the results of every solver, in `double` and in `single`, with the results of the Rust core on a large set of test problems. The compared values are the root bits, the counts, the stop reason and the error status. They agree exactly. A test also checks public arithmetic functions. This is a test of many problems. It is not a guarantee for all inputs. For the accuracy of the methods themselves, see the validation report in the repository.

## Release notes

Newest first. This list holds only what a user of MATLAB and Octave can see. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-roots/blob/main/CHANGELOG.md).

- **0.2.0:** the package version is 0.2.0. New functions: polynomial roots, count and isolation of real roots, and solvers for systems of equations. The C library gives the details of an error, and the MATLAB error struct uses them (the fields in the table above).
- **0.1.2 (2026-12-14):** the package version is 0.1.2. No change to the functions or their results.
- **0.1.1:** the package version is 0.1.1. It is in this repository only, in no package registry.
- **0.1.0 (Rust crate, 2026-12-08):** the first release of the core. It has bisection, Brent, TOMS 748, Chandrupatla, ITP, Ridders, Newton, Halley and bracket expansion, for f32 and f64.

## Help

Ask a question or report a problem on [the issues page](https://github.com/ricemath/ricemath-roots/issues).

## Technical notes

These notes are for maintainers.

### Status

Parts 1 to 3 are done: all solvers, both precisions, fixture and catalog replay, a checked example, and a tested package. Nothing is published.

### Checks that the gate does not run

The MATLAB `mex` build and `checkcode` are not run by the gate: no MATLAB licence is available. The owner should run `checkcode` on the `.m` files and verify `mex`. The package builder requires Octave.

### Callbacks

Each invocation counts as one evaluation. Nonfinite function values are errors. Nonfinite derivatives cause a safeguarded bisection step. The callback guard saves the first user exception and supplies NaN to the library. After the library returns, it rethrows the error with its identifier. User exceptions never unwind through the library. Nested calls have separate exception state.

### Bits

Results are the Rust bits: the gateway converts C structs to MATLAB structs. The gate checks catalog bits, counts, stops and statuses for all solvers and precisions, plus public arithmetic callbacks and independent fixture routes.

### C names

Each solver maps to a C function `rm_roots_<name>_detail` with an `_f32` twin: `bisect`, `brent`, `toms748`, `chandrupatla`, `itp`, `ridders`, `newton`, `halley` and `expand_bracket`. `default_options` maps to `rm_roots_options_default` and `version` to `rm_roots_version` (no f32 twin).

### Lint and tests

The gate runs `mh_style`, `mh_lint`, and `mh_metric --ci` on `matlab/`, using `matlab/miss_hit.cfg`. A lint exception must include a reason and use `%| pragma Justify(mh_metric, "metric", "reason");` or `% mh:ignore_style -- reason`.

Check generated C with `python3 -I tools/matlab/gen_mex.py --check`; never edit it by hand. The gate lints gateway C, builds the MEX, and runs `matlab/tests/run_tests.m` under Octave, including all `%!test` blocks and fixture/catalog replay. `test_docs.m` compares the Quick start script and its output exactly, names the first differing line, and tests a deliberate mismatch. It also checks that each function section has the form of this page. `test_pkg.m` builds, installs, loads and calls the package in an isolated Octave process with temporary prefixes and registries. It removes source paths, uninstalls, and uses `onCleanup` for cleanup. The new tests take less than one minute.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
