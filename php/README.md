# PHP roots

**Languages:** [Rust](https://github.com/ricemath/ricemath-roots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-roots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-roots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-roots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-roots/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-roots/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-roots/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-roots/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-roots/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-roots/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-roots/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-roots/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-roots/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-roots/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-roots/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-roots/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-roots/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-roots/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-roots/blob/main/blood/README.md)

Find where a function gives zero. Supply your function and an interval with a sign change.
The library returns a root, the function value, an interval and evaluation counts.
It uses the C library through the PHP FFI extension. It needs PHP 8.2 or newer with `ext-ffi`.

## Install

Build the C library first, from a checkout of the repository:

```sh
cargo build --release -p ricemath-roots-capi
```

Then add the `php/` folder of the checkout to your project with a Composer path repository. In your
`composer.json`, put the path to that folder in `url`:

```json
{
    "repositories": [
        { "type": "path", "url": "/path/to/ricemath-roots/php" }
    ],
    "require": {
        "ricemath/roots": "*"
    }
}
```

Then run `composer install`. The package has one requirement, the PHP extension `ext-ffi`, and no other
package. A package in the Composer registry comes with a later release; until then use the path repository.

The package does not hold the C library. Put the C library for your operating system where the
loader can find it. The file is `libricemath_roots_capi.so` on Linux, `libricemath_roots_capi.dylib`
on macOS and `ricemath_roots_capi.dll` on Windows. Use a library built for the architecture of your PHP.

The loader tries, in order:

1. The file named by the environment variable `RICEMATH_ROOTS_LIB`.
2. The file in the folder `lib/` of the package (next to `src/`).
3. The system search for the file name (for example `LD_LIBRARY_PATH` on Linux).

If none works, the first call throws `RootsException` with kind `Library`. Its `reason` names the files
that were tried.

**FFI must be enabled.** The PHP setting `ffi.enable` has three values. `true` allows FFI everywhere.
`preload` (the default) allows FFI in the command line and in preloaded files only. `false` turns it off.
On a web server (PHP-FPM or Apache) the default blocks FFI in request code. Use one of these:

- Set `ffi.enable=true` in `php.ini` for a server that runs only your own code.
- Keep `ffi.enable=preload` and add a preload file with `opcache.preload=/path/preload.php`.
  The preload file loads the package once, when the server starts. It must require the files of
  `src/`, so that the classes are ready before the first request:

```php
<?php
foreach (['ErrorKind', 'Stop', 'Options', 'Result', 'Bracket', 'Derivatives', 'RootsException', 'Roots'] as $name) {
    require_once __DIR__ . '/vendor/ricemath/roots/src/' . $name . '.php';
}
```

The library itself is opened on the first call of a solver, in the request. With `preload` that
works only when the opening happens in code that was preloaded, so with a web server also set
`ffi.enable=true` unless you preload your own wrapper. If `ffi.enable` blocks FFI, the error text of
the `Library` error says so.

To use the sources without Composer, get the [PHP sources](https://github.com/ricemath/ricemath-roots/tree/main/php)
and `require` the files of `src/` in the order of the list above.

## Complete example

Save this program as `example.php` in a folder that has `vendor/autoload.php`.
Set `RICEMATH_ROOTS_LIB` to the path of your C library, then run `php example.php`.

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\Roots\Roots;

$result = Roots::brent(static fn (float $x): float => $x * $x - 2, 0.0, 2.0);
printf("root = %.10f\n", $result->root);
```

Output:

```text
root = 1.4142135624
```

## Errors

Every failed C operation throws `RiceMath\Roots\RootsException`. Its property `kind` is the enum
`ErrorKind`: `NoSignChange`, `NonFiniteValue`, `InvalidInput`, `IterationLimit`, `NullPointer`, `Panic`,
`UnknownError` or `Library`. The properties `x`, `value`, `lo`, `hi`, `fLo`, `fHi` and `reason` are the
error data of the C library. Unused numeric properties are NaN. The message of the exception shows every
property. An iteration limit gives the best estimate in `x` and the remaining interval in `lo` and `hi`.
A rejected call never stops the PHP process.

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\Roots\Roots;
use RiceMath\Roots\RootsException;

try {
    Roots::brent(static fn (float $x): float => $x * $x + 1, -1.0, 1.0);
} catch (RootsException $error) {
    echo $error->kind->name, "\n";
    echo $error->lo, ' ', $error->hi, "\n";
}
```

Output:

```text
NoSignChange
-1 1
```

If your own function throws an exception, the binding catches it inside the callback and returns NaN to
the C library, which stops the solve. The binding waits for the C call to return and then throws the
same exception object again. No exception passes through C. A function that returns something that is
not a number (or, for `newton` and `halley`, not a `Derivatives` object) throws `TypeError` in the same way.
Callbacks run on the calling thread. A callback may start another solve. `maxIter` and `maxSteps` must be
from 0 to 4294967295; other values throw `InvalidInput` before the C call.

## Functions

All functions are static methods of `RiceMath\Roots\Roots`. Each solver has a double method (for example
`brent`) and a single-precision method with the suffix `F32` (for example `brentF32`). PHP numbers are
doubles, so an `F32` method gives the C library single-precision tolerances and rounds the results to single
precision. Results are readonly objects: `Result` (`root`, `value`, `lo`, `hi`, `iterations`,
`evaluations`, `stop`), `Bracket` (`lo`, `hi`, `fLo`, `fHi`, `evaluations`) and `Options`
(`xtol`, `rtol`, `maxIter`). `stop` is the enum `Stop`: `ExactZero`, `Tolerance` or `NoProgress`.
Pass `null` (or no argument) as `options` to use `Roots::optionsDefault()`.
A derivative function returns `new Derivatives($value, $d1, $d2)`. For Newton, leave `d2` at zero;
Halley uses both derivatives.

Unit U is the unit of input x. Unit V is the unit of your function value.
The library does not choose or convert units. Relative tolerances and counts have no unit.

### bisect

**In plain words:** Finds a root by cutting the interval in half again and again. Use it when you want the simplest and most certain method. It is slow, but it always works on a valid bracket.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. You can give them in any order.
- `options`: the settings (see `Roots::optionsDefault()`). `xtol` and `rtol` are finite and at least 0. `maxIter` is a count and is at least 1.

**Result:** The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped.

**It fails when:** `f(a)` and `f(b)` have the same sign and neither is 0; an end is not finite; an option is not valid; `f` returns NaN or infinity; or the search uses `maxIter` iterations before it meets the tolerance.

### brent

**In plain words:** Finds a root in an interval quickly and safely. Use it as your first choice when you have a bracket and no derivative.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. You can give them in any order.
- `options`: the settings (see `Roots::optionsDefault()`). `xtol` and `rtol` are finite and at least 0. `maxIter` is a count and is at least 1.

**Result:** The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped.

**It fails when:** `f(a)` and `f(b)` have the same sign and neither is 0; an end is not finite; an option is not valid; `f` returns NaN or infinity; or the search uses `maxIter` iterations before it meets the tolerance.

### toms748

**In plain words:** Finds a root in an interval with few calls of your function. Use it when each call is slow or costly.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. You can give them in any order.
- `options`: the settings (see `Roots::optionsDefault()`). `xtol` and `rtol` are finite and at least 0. `maxIter` is a count and is at least 1.

**Result:** The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped.

**It fails when:** `f(a)` and `f(b)` have the same sign and neither is 0; an end is not finite; an option is not valid; `f` returns NaN or infinity; or the search uses `maxIter` iterations before it meets the tolerance.

### chandrupatla

**In plain words:** Finds a root in an interval with a good mix of speed and safety. Use it when you want a method that is quick on smooth functions and still safe on hard ones.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. You can give them in any order.
- `options`: the settings (see `Roots::optionsDefault()`). `xtol` and `rtol` are finite and at least 0. `maxIter` is a count and is at least 1.

**Result:** The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped.

**It fails when:** `f(a)` and `f(b)` have the same sign and neither is 0; an end is not finite; an option is not valid; `f` returns NaN or infinity; or the search uses `maxIter` iterations before it meets the tolerance.

### itp

**In plain words:** Finds a root in an interval and bounds the work that it needs. Use it when you want a fast method with a firm limit on the number of steps.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. You can give them in any order.
- `options`: the settings (see `Roots::optionsDefault()`). `xtol` and `rtol` are finite and at least 0. `maxIter` is a count and is at least 1.

**Result:** The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped.

**It fails when:** `f(a)` and `f(b)` have the same sign and neither is 0; an end is not finite; an option is not valid; `f` returns NaN or infinity; or the search uses `maxIter` iterations before it meets the tolerance.

### ridders

**In plain words:** Finds a root in an interval with a smooth, steady search. Use it when the function is smooth and you want a simple method that is faster than halving.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. You can give them in any order.
- `options`: the settings (see `Roots::optionsDefault()`). `xtol` and `rtol` are finite and at least 0. `maxIter` is a count and is at least 1.

**Result:** The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped.

**It fails when:** `f(a)` and `f(b)` have the same sign and neither is 0; an end is not finite; an option is not valid; `f` returns NaN or infinity; or the search uses `maxIter` iterations before it meets the tolerance.

### newton

**In plain words:** Finds a root when you can also give the slope of the function. Use it when the slope is easy to write and you have a good first guess.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns a `Derivatives` object with `value = f(x)`, `d1 = f'(x)` and `d2 = 0`; the slope `f'(x)` has unit V per U. It must return a finite function value.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. `f` must change sign between them.
- `x0`: the first guess (unit U). It is finite and inside the closed interval.
- `options`: the settings (see `Roots::optionsDefault()`). `xtol` and `rtol` are finite and at least 0. `maxIter` is a count and is at least 1.

**Result:** The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped.

**It fails when:** an end or `x0` is not finite; `x0` is outside the interval; an option is not valid; the values at the ends have the same sign and neither is 0; `f` returns a NaN or infinite function value; or the search uses `maxIter` iterations first.

### halley

**In plain words:** Finds a root when you can give the slope and the slope of the slope. Use it when both are easy to write and you want fewer steps.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns a `Derivatives` object with `value = f(x)`, `d1 = f'(x)` and `d2 = f''(x)`; the second derivative has unit V per U squared. It must return a finite function value.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. `f` must change sign between them.
- `x0`: the first guess (unit U). It is finite and inside the closed interval.
- `options`: the settings (see `Roots::optionsDefault()`). `xtol` and `rtol` are finite and at least 0. `maxIter` is a count and is at least 1.

**Result:** The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped.

**It fails when:** an end or `x0` is not finite; `x0` is outside the interval; an option is not valid; the values at the ends have the same sign and neither is 0; `f` returns a NaN or infinite function value; or the search uses `maxIter` iterations first.

### expandBracket

**In plain words:** Looks for an interval with a sign change when you only know a place to start. It makes the interval wider again and again, around the same centre. Use it before `brent` or `bisect`.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
- `a` and `b`: the start interval (unit U). Both are finite. You can give them in any order.
- `factor`: how much the width grows at each step. It is dimensionless, finite and greater than 1. A value of 2 doubles the width.
- `maxSteps`: the largest number of widening steps. It is a count. It can be 0, and then the function only checks the start interval.

**Result:** The ends `lo` and `hi` (unit U), the values `fLo` and `fHi` (unit V), and the number of calls of `f`. Give `lo` and `hi` to a solver.

**It fails when:** `factor` is not finite or is not greater than 1; an end is not finite (also after a widening that overflows); `f` returns NaN or infinity; or no zero and no sign change appear within `maxSteps`.

### optionsDefault

`Roots::optionsDefault()` calls `rm_roots_options_default` and returns an `Options` object.
`Roots::optionsDefaultF32()` calls `rm_roots_options_default_f32` for single precision.
These methods take no input. The C library supplies the absolute tolerance in U,
the dimensionless relative tolerance and the iteration count.
Create a new `Options` object to choose different tolerances.

### version

`Roots::version()` calls `rm_roots_version`. It takes no input and returns the version text of the C library.

### statusName

`Roots::statusName(int $status)` calls `rm_roots_status_name` and returns the text name of a status code.
It returns `unknown` for a code that the C library does not know.

## Systems of equations

A system has n equations in n unknowns (n from 1 to 50). Your PHP function takes an array of the `n` unknowns
(unit U for each) and returns an array of the `n` residuals (unit V for each). The binding makes the work array
with the length that `systemWorkLen` gives. Each method has an `F32` form for single precision.

### systemWorkLen

`Roots::systemWorkLen(int $n)` calls `rm_roots_system_work_len`. It returns 2 n^2 + 11 n, or 0 for `n` outside
1 to 50. You do not need it to solve a system.

### systemOptionsDefault

`Roots::systemOptionsDefault()` calls `rm_roots_system_options_default` and `Roots::systemOptionsDefaultF32()`
calls the `_f32` form. Each returns a `SystemOptions` object: `fTol` (residual tolerance, unit V), `xTol`
(step tolerance, unit U), `maxEvals` (a count) and `scale` and `step` (null, or `n` values above 0 each).

### solveSystem

**What it does:** finds x with F(x) = 0, using a difference Jacobian.

**Inputs:** `$f`, a PHP function from an array of floats to an array of numbers; `$x0`, the start point, an
array of 1 to 50 numbers; `$options`, a `SystemOptions` or `null` for the defaults.

**Result:** a `SystemRoot` object with `x`, `f` (the residuals at the root), `stop` (the enum `SystemStop`:
`Residual`, `Step`, `NoProgress` or `EvaluationLimit`), `residual`, `condition` (estimate for the Jacobian),
`iterations`, `evaluations` and `jacobianEvaluations`.

**It fails when:** `$x0` has 0 or more than 50 values, `scale` or `step` has not `n` values, an option is not
valid, or your function returns an array of the wrong length: it throws `RootsException` with kind
`InvalidInput`. If a residual at the start is not finite, the kind is `NonFiniteValue`. If your function throws,
the solve stops and the same exception reaches you; the process does not stop.

Example: two equations, `x^2 + y^2 = 4` and `x y = 1`, from the start point (2, 0.5):

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\Roots\Roots;

$r = Roots::solveSystem(
    static fn (array $v): array => [$v[0] * $v[0] + $v[1] * $v[1] - 4.0, $v[0] * $v[1] - 1.0],
    [2.0, 0.5],
);
printf("x = %.6f, y = %.6f\n", $r->x[0], $r->x[1]);
```

Output:

```text
x = 1.931852, y = 0.517638
```

### solveSystemWithJacobian

`Roots::solveSystemWithJacobian($f, $jac, $x0, $options)` does the same with your Jacobian. `$jac` takes the
array of unknowns and returns a flat array of the `n * n` derivatives row by row: element `i * n + j` is the
derivative of equation `i` by unknown `j`. Inputs, result and errors are as for `solveSystem`; an exception
thrown by `$jac` reaches you too. For the two equations above, `$jac` returns `[2 * $x, 2 * $y, $y, $x]`.

## C header coverage

Every solver method calls the `_detail` entry of the C library, so that every failure has its error data.
The system methods call the system functions of the C header. Some C functions have no call of their own: the PHP method of the same name uses the `_detail` entry. The table in
[docs/language-coverage.md](../docs/language-coverage.md) lists each one with its reason.

The roots of a polynomial are not in this language yet: the PHP page covers the scalar solvers only.
Use the Java package of this repository for these functions:

- `rm_roots_quadratic`
- `rm_roots_quadratic_f32`
- `rm_roots_cubic`
- `rm_roots_cubic_f32`
- `rm_roots_polynomial`
- `rm_roots_polynomial_f32`
- `rm_roots_polynomial_errors`
- `rm_roots_polynomial_errors_f32`
- `rm_roots_polynomial_work_len`

The PHP binding does not offer the real root count and isolation functions yet, so these C functions have no PHP call.
Use the C or C# binding for them:

- `rm_roots_count_real_roots`
- `rm_roots_count_positive_roots`
- `rm_roots_count_negative_roots`
- `rm_roots_has_multiple_root`
- `rm_roots_sign_changes`
- `rm_roots_root_bound`
- `rm_roots_count_real_roots_rational`
- `rm_roots_count_real_roots_in`
- `rm_roots_count_real_roots_in_rational`
- `rm_roots_isolate_real_roots`
- `rm_roots_refine_real_roots`
- `rm_roots_real_roots`

All other functions of the C header are called: the options defaults, the status name, the version
and the `_detail` solvers.

Not in this language: attach_derivative

The C header has no `attach_derivative` function, dual-number type or slice argument.

## Release notes

- 0.2.0: PHP binding with FFI for eight solvers, bracket expansion, default options, error data,
  status names and the library version. Both precisions are supported.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
