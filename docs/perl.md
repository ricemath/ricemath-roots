# Math::RiceMath::Roots, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-roots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-roots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-roots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-roots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-roots/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-roots/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-roots/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-roots/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-roots/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-roots/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-roots/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-roots/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-roots/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-roots/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-roots/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-roots/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-roots/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-roots/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-roots/blob/main/blood/README.md)

Many problems ask this question: for which input does a calculation give zero? This library answers it. The answer is called a root. For example, you know the balance of a loan after 12 months, and you want the interest rate that makes the balance zero. You write the calculation as a function. You give the library an interval where the answer must be. It returns the number that you want. Engineers, scientists and programmers use it. This page is for Perl. The same functions exist in other languages: use the Languages line above.

`Math::RiceMath::Roots` is the Perl module of the library. It works with Perl numbers. It calls the C library through FFI::Platypus. Each function also has a single-precision twin with the suffix `_f32`.

## Install

Install the module from CPAN. The module is at [https://metacpan.org/pod/Math::RiceMath::Roots](https://metacpan.org/pod/Math::RiceMath::Roots).

The module needs the C library `libricemath_roots_capi`. Use one of these ways to provide it:

- Download a prebuilt C library from [https://github.com/ricemath/ricemath-roots/releases](https://github.com/ricemath/ricemath-roots/releases). Then set `RICEMATH_ROOTS_LIB` to the path of the shared library file.
- Install the C library into a system library path.

```sh
cpanm Math::RiceMath::Roots
```

- This command installs the module and FFI::Platypus 2.x.
- For a local library, run `cpanm --local-lib ~/perl5 Math::RiceMath::Roots`. Then run `eval "$(perl -I ~/perl5/lib/perl5 -Mlocal::lib)"` first.

To build from source instead, use a checkout of the repository.

```sh
cargo build --release -p ricemath-roots-capi
cpanm --local-lib ~/perl5 FFI::Platypus
perl -Iperl/lib perl/examples/example.pl
```

- First command: it builds the C library `target/release/libricemath_roots_capi.so` (`.dylib` on macOS). It needs a Rust toolchain.
- Second command: it installs FFI::Platypus 2.x. Skip it when your system already has the package. For a local library, run `eval "$(perl -I ~/perl5/lib/perl5 -Mlocal::lib)"` first.
- Third command: it runs the example. `-Iperl/lib` makes the module in the checkout visible to Perl.
- Version: `Math::RiceMath::Roots` 0.2.0. The module needs FFI::Platypus 2.x and no other module outside the Perl standard library.
- Platforms: Linux and macOS, where the C library builds.
- Other library file: set the variable `RICEMATH_ROOTS_LIB` to the path of a shared library before you load the module.
- Import line: `use Math::RiceMath::Roots qw(bisect brent);`. The module exports nothing by default.

## Quick start

The first program gets a result. It finds the root of `x*x - 2` in the interval from 0 to 2.

```perl
use strict;
use warnings;
use Math::RiceMath::Roots qw(brent);

my $result = brent( sub { my ($x) = @_; return $x * $x - 2; }, 0, 2 );
printf "root %.10g after %d calls, stop: %s\n", $result->{root}, $result->{evaluations}, $result->{stop};
```

```text
root 1.414213562 after 18 calls, stop: tolerance
```

The second program shows an error. The function `x*x + 1` has no root, and the interval has no sign change.

```perl
use strict;
use warnings;
use Math::RiceMath::Roots qw(bisect);

my $ok = eval {
    bisect( sub { my ($x) = @_; return $x * $x + 1; }, -1, 1 );
    1;
};
my $error = $@;
if ( !$ok && ref $error && $error->isa('Math::RiceMath::Roots::Error::NoSignChange') ) {
    printf "no sign change: f(lo)=%g f(hi)=%g\n", $error->f_lo, $error->f_hi;
}
```

```text
no sign change: f(lo)=2 f(hi)=2
```

## Functions

In this page, U is the unit of the input `x`, and V is the unit of the output `f(x)`. The library does not check units.
Each function has its own section below. Click a name in the table to go there.

| Name | Use |
|---|---|
| [`bisect`](#bisect) | Finds a root by cutting the interval in half again and again. |
| [`brent`](#brent) | Finds a root in an interval quickly and safely. |
| [`toms748`](#toms748) | Finds a root in an interval with few calls of your function. |
| [`chandrupatla`](#chandrupatla) | Finds a root in an interval with a good mix of speed and safety. |
| [`itp`](#itp) | Finds a root in an interval and bounds the work that it needs. |
| [`ridders`](#ridders) | Finds a root in an interval with a smooth, steady search. |
| [`newton`](#newton) | Finds a root when you can also give the slope of the function. |
| [`halley`](#halley) | Finds a root when you can give the slope and the slope of the slope. |
| [`expand_bracket`](#expand_bracket) | Looks for an interval with a sign change when you only know a place to start. |
| [`default_options`](#default_options) | Gives you the standard settings. |

Not in this language yet: solve_system, solve_system_with_jacobian and their `_f32` twins (systems of equations). The C export exists; the Perl binding is not written yet.

Not in this language: attach_derivative, bisect_batch, chandrupatla_batch, batch_kernel, Options::tolerance, Options::converged, Options::validate.
The Perl module has no batch functions, no function that gives the derivative of a root, and no separate settings object. The settings are a plain hash.

Every function has a twin with the suffix `_f32` for single precision: `bisect_f32`, `brent_f32`, `toms748_f32`, `chandrupatla_f32`, `itp_f32`, `ridders_f32`, `newton_f32`, `halley_f32`, `expand_bracket_f32`, `quadratic_roots_f32`, `cubic_roots_f32`, `polynomial_roots_f32`, `polynomial_root_errors_f32` and `default_options_f32`. A twin takes the same arguments and gives the same result keys. Its inputs, options and callback results are rounded to single precision.

A callback is a code reference. A scalar callback returns the function value. The callback of `newton` returns `($value, $d1)`. The callback of `halley` returns `($value, $d1, $d2)`. Each call counts as one evaluation. Pass `%opt` as key/value pairs, for example `max_iter => 200`.

### `bisect`

- **In plain words:** Finds a root by cutting the interval in half again and again. Use it when you want the simplest and most certain method. It is slow, but it always works on a valid bracket.

- **Call:** `bisect($f, $a, $b, %opt)`
  Single precision: `bisect_f32($f, $a, $b, %opt)`. It gives the same result keys.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$f` | code reference | U in, V out | Your function. It returns one number. | It must return a finite number. |
  | `$a`, `$b` | number | U | The two ends of the interval. | Both are finite. Any order. |
  | `%opt` | key/value pairs | none | The settings: `xtol`, `rtol` and `max_iter`. See `default_options`. | `xtol` and `rtol` are finite and at least 0. `max_iter` is a whole number from 1 to 4294967295. An unknown name is an error. |
- **Result:** A hash reference. Keys:
  - `root` (number, unit U): the root.
  - `value` (number, unit V): the function value at `root`.
  - `lo`, `hi` (numbers, unit U): the final interval. It can be wider after `exact_zero`.
  - `iterations` (integer): the number of rounds.
  - `evaluations` (integer): the number of calls of your function.
  - `stop` (string): why the search stopped: `exact_zero`, `tolerance` or `no_progress`.
- **Errors:**
  - `Math::RiceMath::Roots::Error::NoSignChange` (fields: `lo`, `hi`, `f_lo`, `f_hi`). Cause: Cause: `f(a)` and `f(b)` have the same sign and neither is 0. Correct it: Give an interval with a sign change. `expand_bracket` can find one.
  - `Math::RiceMath::Roots::Error::NonFiniteValue` (fields: `x`, `value`). Cause: Cause: your function returned NaN or infinity at `x`. Correct it: Make `f` return a finite number inside the interval.
  - `Math::RiceMath::Roots::Error::InvalidInput` (fields: `reason`). Cause: Cause: An end is not finite, or an option is not valid. `reason` names the cause. Correct it: Correct the argument that `reason` names.
  - `Math::RiceMath::Roots::Error::IterationLimit` (fields: `best`, `lo`, `hi`, `iterations`, `evaluations`). Cause: Cause: The search used `max_iter` rounds before it met the tolerance. The error object holds `best`, `lo`, `hi`, `iterations` and `evaluations`. Correct it: Raise the option `max_iter` or make the tolerance larger.
  - A plain string error. Cause: your code reference died, returned too few values or a value that is not a number, or you gave an unknown option name. Correct it: Fix the callback or the option name. A `die` in your callback reaches you with its own string or object.
- **Method:** Bisection: it halves the interval and keeps the half with the sign change.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Roots qw(bisect);

my $f = sub { my ($x) = @_; return $x * $x - 2; };
my $r = bisect( $f, 0, 2 );
printf "root %.10g, %d iterations, %d calls\n", $r->{root}, $r->{iterations}, $r->{evaluations};
```

```text
root 1.414213562, 40 iterations, 42 calls
```

### `brent`

- **In plain words:** Finds a root in an interval quickly and safely. Use it as your first choice when you have a bracket and no derivative.

- **Call:** `brent($f, $a, $b, %opt)`
  Single precision: `brent_f32($f, $a, $b, %opt)`. It gives the same result keys.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$f` | code reference | U in, V out | Your function. It returns one number. | It must return a finite number. |
  | `$a`, `$b` | number | U | The two ends of the interval. | Both are finite. Any order. |
  | `%opt` | key/value pairs | none | The settings: `xtol`, `rtol` and `max_iter`. See `default_options`. | `xtol` and `rtol` are finite and at least 0. `max_iter` is a whole number from 1 to 4294967295. An unknown name is an error. |
- **Result:** A hash reference. Keys:
  - `root` (number, unit U): the root.
  - `value` (number, unit V): the function value at `root`.
  - `lo`, `hi` (numbers, unit U): the final interval. It can be wider after `exact_zero`.
  - `iterations` (integer): the number of rounds.
  - `evaluations` (integer): the number of calls of your function.
  - `stop` (string): why the search stopped: `exact_zero`, `tolerance` or `no_progress`.
- **Errors:**
  - `Math::RiceMath::Roots::Error::NoSignChange` (fields: `lo`, `hi`, `f_lo`, `f_hi`). Cause: Cause: `f(a)` and `f(b)` have the same sign and neither is 0. Correct it: Give an interval with a sign change. `expand_bracket` can find one.
  - `Math::RiceMath::Roots::Error::NonFiniteValue` (fields: `x`, `value`). Cause: Cause: your function returned NaN or infinity at `x`. Correct it: Make `f` return a finite number inside the interval.
  - `Math::RiceMath::Roots::Error::InvalidInput` (fields: `reason`). Cause: Cause: An end is not finite, or an option is not valid. `reason` names the cause. Correct it: Correct the argument that `reason` names.
  - `Math::RiceMath::Roots::Error::IterationLimit` (fields: `best`, `lo`, `hi`, `iterations`, `evaluations`). Cause: Cause: The search used `max_iter` rounds before it met the tolerance. The error object holds `best`, `lo`, `hi`, `iterations` and `evaluations`. Correct it: Raise the option `max_iter` or make the tolerance larger.
  - A plain string error. Cause: your code reference died, returned too few values or a value that is not a number, or you gave an unknown option name. Correct it: Fix the callback or the option name. A `die` in your callback reaches you with its own string or object.
- **Method:** Brent's method: it uses interpolation and falls back to halving when the interpolation is poor.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Roots qw(brent);

my $f = sub { my ($x) = @_; return $x * $x - 2; };
my $r = brent( $f, 0, 2 );
printf "root %.10g, %d iterations, %d calls\n", $r->{root}, $r->{iterations}, $r->{evaluations};
```

```text
root 1.414213562, 16 iterations, 18 calls
```

### `toms748`

- **In plain words:** Finds a root in an interval with few calls of your function. Use it when each call is slow or costly.

- **Call:** `toms748($f, $a, $b, %opt)`
  Single precision: `toms748_f32($f, $a, $b, %opt)`. It gives the same result keys.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$f` | code reference | U in, V out | Your function. It returns one number. | It must return a finite number. |
  | `$a`, `$b` | number | U | The two ends of the interval. | Both are finite. Any order. |
  | `%opt` | key/value pairs | none | The settings: `xtol`, `rtol` and `max_iter`. See `default_options`. | `xtol` and `rtol` are finite and at least 0. `max_iter` is a whole number from 1 to 4294967295. An unknown name is an error. |
- **Result:** A hash reference. Keys:
  - `root` (number, unit U): the root.
  - `value` (number, unit V): the function value at `root`.
  - `lo`, `hi` (numbers, unit U): the final interval. It can be wider after `exact_zero`.
  - `iterations` (integer): the number of rounds.
  - `evaluations` (integer): the number of calls of your function.
  - `stop` (string): why the search stopped: `exact_zero`, `tolerance` or `no_progress`.
- **Errors:**
  - `Math::RiceMath::Roots::Error::NoSignChange` (fields: `lo`, `hi`, `f_lo`, `f_hi`). Cause: Cause: `f(a)` and `f(b)` have the same sign and neither is 0. Correct it: Give an interval with a sign change. `expand_bracket` can find one.
  - `Math::RiceMath::Roots::Error::NonFiniteValue` (fields: `x`, `value`). Cause: Cause: your function returned NaN or infinity at `x`. Correct it: Make `f` return a finite number inside the interval.
  - `Math::RiceMath::Roots::Error::InvalidInput` (fields: `reason`). Cause: Cause: An end is not finite, or an option is not valid. `reason` names the cause. Correct it: Correct the argument that `reason` names.
  - `Math::RiceMath::Roots::Error::IterationLimit` (fields: `best`, `lo`, `hi`, `iterations`, `evaluations`). Cause: Cause: The search used `max_iter` rounds before it met the tolerance. The error object holds `best`, `lo`, `hi`, `iterations` and `evaluations`. Correct it: Raise the option `max_iter` or make the tolerance larger.
  - A plain string error. Cause: your code reference died, returned too few values or a value that is not a number, or you gave an unknown option name. Correct it: Fix the callback or the option name. A `die` in your callback reaches you with its own string or object.
- **Method:** TOMS 748: it uses higher-order interpolation inside the bracket and keeps the bracket valid.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Roots qw(toms748);

my $f = sub { my ($x) = @_; return $x * $x - 2; };
my $r = toms748( $f, 0, 2 );
printf "root %.10g, %d iterations, %d calls\n", $r->{root}, $r->{iterations}, $r->{evaluations};
```

```text
root 1.414213562, 4 iterations, 11 calls
```

### `chandrupatla`

- **In plain words:** Finds a root in an interval with a good mix of speed and safety. Use it when you want a method that is quick on smooth functions and still safe on hard ones.

- **Call:** `chandrupatla($f, $a, $b, %opt)`
  Single precision: `chandrupatla_f32($f, $a, $b, %opt)`. It gives the same result keys.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$f` | code reference | U in, V out | Your function. It returns one number. | It must return a finite number. |
  | `$a`, `$b` | number | U | The two ends of the interval. | Both are finite. Any order. |
  | `%opt` | key/value pairs | none | The settings: `xtol`, `rtol` and `max_iter`. See `default_options`. | `xtol` and `rtol` are finite and at least 0. `max_iter` is a whole number from 1 to 4294967295. An unknown name is an error. |
- **Result:** A hash reference. Keys:
  - `root` (number, unit U): the root.
  - `value` (number, unit V): the function value at `root`.
  - `lo`, `hi` (numbers, unit U): the final interval. It can be wider after `exact_zero`.
  - `iterations` (integer): the number of rounds.
  - `evaluations` (integer): the number of calls of your function.
  - `stop` (string): why the search stopped: `exact_zero`, `tolerance` or `no_progress`.
- **Errors:**
  - `Math::RiceMath::Roots::Error::NoSignChange` (fields: `lo`, `hi`, `f_lo`, `f_hi`). Cause: Cause: `f(a)` and `f(b)` have the same sign and neither is 0. Correct it: Give an interval with a sign change. `expand_bracket` can find one.
  - `Math::RiceMath::Roots::Error::NonFiniteValue` (fields: `x`, `value`). Cause: Cause: your function returned NaN or infinity at `x`. Correct it: Make `f` return a finite number inside the interval.
  - `Math::RiceMath::Roots::Error::InvalidInput` (fields: `reason`). Cause: Cause: An end is not finite, or an option is not valid. `reason` names the cause. Correct it: Correct the argument that `reason` names.
  - `Math::RiceMath::Roots::Error::IterationLimit` (fields: `best`, `lo`, `hi`, `iterations`, `evaluations`). Cause: Cause: The search used `max_iter` rounds before it met the tolerance. The error object holds `best`, `lo`, `hi`, `iterations` and `evaluations`. Correct it: Raise the option `max_iter` or make the tolerance larger.
  - A plain string error. Cause: your code reference died, returned too few values or a value that is not a number, or you gave an unknown option name. Correct it: Fix the callback or the option name. A `die` in your callback reaches you with its own string or object.
- **Method:** Chandrupatla's method: it uses quadratic interpolation and falls back to halving.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Roots qw(chandrupatla);

my $f = sub { my ($x) = @_; return $x * $x - 2; };
my $r = chandrupatla( $f, 0, 2 );
printf "root %.10g, %d iterations, %d calls\n", $r->{root}, $r->{iterations}, $r->{evaluations};
```

```text
root 1.414213562, 7 iterations, 9 calls
```

### `itp`

- **In plain words:** Finds a root in an interval and bounds the work that it needs. Use it when you want a fast method with a firm limit on the number of steps.

- **Call:** `itp($f, $a, $b, %opt)`
  Single precision: `itp_f32($f, $a, $b, %opt)`. It gives the same result keys.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$f` | code reference | U in, V out | Your function. It returns one number. | It must return a finite number. |
  | `$a`, `$b` | number | U | The two ends of the interval. | Both are finite. Any order. |
  | `%opt` | key/value pairs | none | The settings: `xtol`, `rtol` and `max_iter`. See `default_options`. | `xtol` and `rtol` are finite and at least 0. `max_iter` is a whole number from 1 to 4294967295. An unknown name is an error. |
- **Result:** A hash reference. Keys:
  - `root` (number, unit U): the root.
  - `value` (number, unit V): the function value at `root`.
  - `lo`, `hi` (numbers, unit U): the final interval. It can be wider after `exact_zero`.
  - `iterations` (integer): the number of rounds.
  - `evaluations` (integer): the number of calls of your function.
  - `stop` (string): why the search stopped: `exact_zero`, `tolerance` or `no_progress`.
- **Errors:**
  - `Math::RiceMath::Roots::Error::NoSignChange` (fields: `lo`, `hi`, `f_lo`, `f_hi`). Cause: Cause: `f(a)` and `f(b)` have the same sign and neither is 0. Correct it: Give an interval with a sign change. `expand_bracket` can find one.
  - `Math::RiceMath::Roots::Error::NonFiniteValue` (fields: `x`, `value`). Cause: Cause: your function returned NaN or infinity at `x`. Correct it: Make `f` return a finite number inside the interval.
  - `Math::RiceMath::Roots::Error::InvalidInput` (fields: `reason`). Cause: Cause: An end is not finite, or an option is not valid. `reason` names the cause. Correct it: Correct the argument that `reason` names.
  - `Math::RiceMath::Roots::Error::IterationLimit` (fields: `best`, `lo`, `hi`, `iterations`, `evaluations`). Cause: Cause: The search used `max_iter` rounds before it met the tolerance. The error object holds `best`, `lo`, `hi`, `iterations` and `evaluations`. Correct it: Raise the option `max_iter` or make the tolerance larger.
  - A plain string error. Cause: your code reference died, returned too few values or a value that is not a number, or you gave an unknown option name. Correct it: Fix the callback or the option name. A `die` in your callback reaches you with its own string or object.
- **Method:** ITP (interpolate, truncate, project): it interpolates, then moves the guess toward the middle of the interval.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Roots qw(itp);

my $f = sub { my ($x) = @_; return $x * $x - 2; };
my $r = itp( $f, 0, 2 );
printf "root %.10g, %d iterations, %d calls\n", $r->{root}, $r->{iterations}, $r->{evaluations};
```

```text
root 1.414213562, 9 iterations, 11 calls
```

### `ridders`

- **In plain words:** Finds a root in an interval with a smooth, steady search. Use it when the function is smooth and you want a simple method that is faster than halving.

- **Call:** `ridders($f, $a, $b, %opt)`
  Single precision: `ridders_f32($f, $a, $b, %opt)`. It gives the same result keys.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$f` | code reference | U in, V out | Your function. It returns one number. | It must return a finite number. |
  | `$a`, `$b` | number | U | The two ends of the interval. | Both are finite. Any order. |
  | `%opt` | key/value pairs | none | The settings: `xtol`, `rtol` and `max_iter`. See `default_options`. | `xtol` and `rtol` are finite and at least 0. `max_iter` is a whole number from 1 to 4294967295. An unknown name is an error. |
- **Result:** A hash reference. Keys:
  - `root` (number, unit U): the root.
  - `value` (number, unit V): the function value at `root`.
  - `lo`, `hi` (numbers, unit U): the final interval. It can be wider after `exact_zero`.
  - `iterations` (integer): the number of rounds.
  - `evaluations` (integer): the number of calls of your function.
  - `stop` (string): why the search stopped: `exact_zero`, `tolerance` or `no_progress`.
- **Errors:**
  - `Math::RiceMath::Roots::Error::NoSignChange` (fields: `lo`, `hi`, `f_lo`, `f_hi`). Cause: Cause: `f(a)` and `f(b)` have the same sign and neither is 0. Correct it: Give an interval with a sign change. `expand_bracket` can find one.
  - `Math::RiceMath::Roots::Error::NonFiniteValue` (fields: `x`, `value`). Cause: Cause: your function returned NaN or infinity at `x`. Correct it: Make `f` return a finite number inside the interval.
  - `Math::RiceMath::Roots::Error::InvalidInput` (fields: `reason`). Cause: Cause: An end is not finite, or an option is not valid. `reason` names the cause. Correct it: Correct the argument that `reason` names.
  - `Math::RiceMath::Roots::Error::IterationLimit` (fields: `best`, `lo`, `hi`, `iterations`, `evaluations`). Cause: Cause: The search used `max_iter` rounds before it met the tolerance. The error object holds `best`, `lo`, `hi`, `iterations` and `evaluations`. Correct it: Raise the option `max_iter` or make the tolerance larger.
  - A plain string error. Cause: your code reference died, returned too few values or a value that is not a number, or you gave an unknown option name. Correct it: Fix the callback or the option name. A `die` in your callback reaches you with its own string or object.
- **Method:** Ridders' method: it uses exponential interpolation and keeps a bracket as a safeguard.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Roots qw(ridders);

my $f = sub { my ($x) = @_; return $x * $x - 2; };
my $r = ridders( $f, 0, 2 );
printf "root %.10g, %d iterations, %d calls\n", $r->{root}, $r->{iterations}, $r->{evaluations};
```

```text
root 1.414213562, 6 iterations, 14 calls
```

### `newton`

- **In plain words:** Finds a root when you can also give the slope of the function. Use it when the slope is easy to write and you have a good first guess.

- **Call:** `newton($f, $a, $b, $x0, %opt)`
  Single precision: `newton_f32($f, $a, $b, $x0, %opt)`. It gives the same result keys.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$f` | code reference | U in; V and V per U (and V per U squared) out | Your function, a code reference. It returns the list `($value, $d1)`: the value and the slope. | The value must be finite. A derivative that is not finite makes the solver take a bisection step. |
  | `$a`, `$b` | number | U | The two ends of the interval. | Both are finite. `$f` must change sign between them. |
  | `$x0` | number | U | The first guess. | Finite and inside the closed interval. |
  | `%opt` | key/value pairs | none | The settings: `xtol`, `rtol` and `max_iter`. See `default_options`. | `xtol` and `rtol` are finite and at least 0. `max_iter` is a whole number from 1 to 4294967295. An unknown name is an error. |
- **Result:** A hash reference. Keys:
  - `root` (number, unit U): the root.
  - `value` (number, unit V): the function value at `root`.
  - `lo`, `hi` (numbers, unit U): the final interval. It can be wider after `exact_zero`.
  - `iterations` (integer): the number of rounds.
  - `evaluations` (integer): the number of calls of your function.
  - `stop` (string): why the search stopped: `exact_zero`, `tolerance` or `no_progress`.
- **Errors:**
  - `Math::RiceMath::Roots::Error::NoSignChange` (fields: `lo`, `hi`, `f_lo`, `f_hi`). Cause: Cause: `f(a)` and `f(b)` have the same sign and neither is 0. Correct it: Give an interval with a sign change. `expand_bracket` can find one.
  - `Math::RiceMath::Roots::Error::NonFiniteValue` (fields: `x`, `value`). Cause: Cause: your function returned NaN or infinity at `x`. Correct it: Make `f` return a finite number inside the interval.
  - `Math::RiceMath::Roots::Error::InvalidInput` (fields: `reason`). Cause: Cause: An end or `$x0` is not finite, `$x0` is outside the interval, or an option is not valid. `reason` names the cause. Correct it: Correct the argument that `reason` names.
  - `Math::RiceMath::Roots::Error::IterationLimit` (fields: `best`, `lo`, `hi`, `iterations`, `evaluations`). Cause: Cause: The search used `max_iter` rounds before it met the tolerance. The error object holds `best`, `lo`, `hi`, `iterations` and `evaluations`. Correct it: Raise the option `max_iter` or make the tolerance larger.
  - A plain string error. Cause: your code reference died, returned too few values or a value that is not a number, or you gave an unknown option name. Correct it: Fix the callback or the option name. A `die` in your callback reaches you with its own string or object.
- **Method:** Newton's method: it follows the tangent line, and it uses bisection when a step is refused.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Roots qw(newton);

my $f = sub { my ($x) = @_; return ( $x * $x - 2, 2 * $x ); };
my $r = newton( $f, 0, 2, 1 );
printf "root %.10g, %d iterations, %d calls\n", $r->{root}, $r->{iterations}, $r->{evaluations};
```

```text
root 1.414213562, 36 iterations, 38 calls
```

### `halley`

- **In plain words:** Finds a root when you can give the slope and the slope of the slope. Use it when both are easy to write and you want fewer steps.

- **Call:** `halley($f, $a, $b, $x0, %opt)`
  Single precision: `halley_f32($f, $a, $b, $x0, %opt)`. It gives the same result keys.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$f` | code reference | U in; V and V per U (and V per U squared) out | Your function, a code reference. It returns the list `($value, $d1, $d2)`: the value, the slope and the slope of the slope. | The value must be finite. A derivative that is not finite makes the solver take a bisection step. |
  | `$a`, `$b` | number | U | The two ends of the interval. | Both are finite. `$f` must change sign between them. |
  | `$x0` | number | U | The first guess. | Finite and inside the closed interval. |
  | `%opt` | key/value pairs | none | The settings: `xtol`, `rtol` and `max_iter`. See `default_options`. | `xtol` and `rtol` are finite and at least 0. `max_iter` is a whole number from 1 to 4294967295. An unknown name is an error. |
- **Result:** A hash reference. Keys:
  - `root` (number, unit U): the root.
  - `value` (number, unit V): the function value at `root`.
  - `lo`, `hi` (numbers, unit U): the final interval. It can be wider after `exact_zero`.
  - `iterations` (integer): the number of rounds.
  - `evaluations` (integer): the number of calls of your function.
  - `stop` (string): why the search stopped: `exact_zero`, `tolerance` or `no_progress`.
- **Errors:**
  - `Math::RiceMath::Roots::Error::NoSignChange` (fields: `lo`, `hi`, `f_lo`, `f_hi`). Cause: Cause: `f(a)` and `f(b)` have the same sign and neither is 0. Correct it: Give an interval with a sign change. `expand_bracket` can find one.
  - `Math::RiceMath::Roots::Error::NonFiniteValue` (fields: `x`, `value`). Cause: Cause: your function returned NaN or infinity at `x`. Correct it: Make `f` return a finite number inside the interval.
  - `Math::RiceMath::Roots::Error::InvalidInput` (fields: `reason`). Cause: Cause: An end or `$x0` is not finite, `$x0` is outside the interval, or an option is not valid. `reason` names the cause. Correct it: Correct the argument that `reason` names.
  - `Math::RiceMath::Roots::Error::IterationLimit` (fields: `best`, `lo`, `hi`, `iterations`, `evaluations`). Cause: Cause: The search used `max_iter` rounds before it met the tolerance. The error object holds `best`, `lo`, `hi`, `iterations` and `evaluations`. Correct it: Raise the option `max_iter` or make the tolerance larger.
  - A plain string error. Cause: your code reference died, returned too few values or a value that is not a number, or you gave an unknown option name. Correct it: Fix the callback or the option name. A `die` in your callback reaches you with its own string or object.
- **Method:** Halley's method: it uses the first and second derivatives for each step, and it uses bisection when a step is refused.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Roots qw(halley);

my $f = sub { my ($x) = @_; return ( $x * $x - 2, 2 * $x, 2 ); };
my $r = halley( $f, 0, 2, 1 );
printf "root %.10g, %d iterations, %d calls\n", $r->{root}, $r->{iterations}, $r->{evaluations};
```

```text
root 1.414213562, 8 iterations, 10 calls
```

### `expand_bracket`

- **In plain words:** Looks for an interval with a sign change when you only know a place to start. It makes the interval wider again and again, around the same centre. Use it before `brent` or `bisect`.

- **Call:** `expand_bracket($f, $a, $b, factor => 2, max_steps => 60)`
  Single precision: `expand_bracket_f32(...)`. It takes the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$f` | code reference | U in, V out | Your function. | It must return a finite number. |
  | `$a`, `$b` | number | U | The start interval. | Both are finite. Any order. |
  | `factor` | number | none | How much the width grows at each step. 2 doubles it. | Finite and greater than 1. Default 2. |
  | `max_steps` | integer | count | The largest number of widening steps. | From 0 to 4294967295. Default 60. With 0, only the start interval is checked. |
- **Result:** A hash reference. Keys:
  - `lo`, `hi` (numbers, unit U): the ends. Give them to a solver.
  - `f_lo`, `f_hi` (numbers, unit V): the function values at `lo` and `hi`.
  - `evaluations` (integer): the number of calls of your function.
- **Errors:**
  - `Math::RiceMath::Roots::Error::InvalidInput` (fields: `reason`). Cause: Cause: `factor` is not finite or not greater than 1, or an end is not finite (also after a widening that overflows). Correct it: Correct the argument that `reason` names.
  - `Math::RiceMath::Roots::Error::NonFiniteValue` (fields: `x`, `value`). Cause: Cause: your function returned NaN or infinity at `x`. Correct it: Make `f` return a finite number inside the interval.
  - `Math::RiceMath::Roots::Error::NoSignChange` (fields: `lo`, `hi`, `f_lo`, `f_hi`). Cause: Cause: No zero and no sign change appeared within `max_steps` steps. Correct it: Raise `max_steps` or `factor`, or change the start interval.
  - A plain string error. Cause: your code reference died, returned too few values or a value that is not a number, or you gave an unknown option name. Correct it: Fix the callback or the option name. A `die` in your callback reaches you with its own string or object.
- **Method:** Widening about a fixed centre: each step multiplies the width by `factor`, and it needs two calls of `f`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Roots qw(expand_bracket);

my $f = sub { my ($x) = @_; return $x * $x - 2; };
my $b = expand_bracket( $f, 2, 3, factor => 2, max_steps => 10 );
printf "[%g, %g] after %d calls\n", $b->{lo}, $b->{hi}, $b->{evaluations};
```

```text
[0.5, 4.5] after 6 calls
```

### `count_real_roots`

Counts the distinct real roots of a polynomial with whole-number coefficients, exactly. Use it before you search for roots.

- Inputs: `$c`, an array reference of integers, constant term first, degree 30 at most. The coefficients have no unit.
- Result: a whole number.
- Errors: `InvalidInput` for an empty array, a degree above 30 or a value that is not an integer. `Overflow` when the exact integer arithmetic overflows. A count is never wrong.

```perl
use Math::RiceMath::Roots qw(count_real_roots);
print count_real_roots( [ 1, -3, 0, 1 ] ), "\n";
```

```text
3
```

The functions below take the same `$c` and raise the same errors.

### `count_positive_roots`

`count_positive_roots($c)`: the distinct positive real roots, as a whole number.

### `count_negative_roots`

`count_negative_roots($c)`: the distinct negative real roots, as a whole number.

### `has_multiple_root`

`has_multiple_root($c)`: 1 when the polynomial has a multiple root, else 0.

### `sign_changes`

`sign_changes($c)`: the number of sign changes of the coefficient list.

### `root_bound`

`root_bound($c)`: a number B (unit of x) so that every real root is in [-B, B].

### `count_real_roots_rational`

`count_real_roots_rational($num, $den)`: the distinct real roots of num/den, as a whole number.

### `count_real_roots_in`

`count_real_roots_in($c, [$an, $ad], [$bn, $bd])`: the distinct real roots in (a, b]. The ends a and b are fractions of integers.

### `count_real_roots_in_rational`

`count_real_roots_in_rational($num, $den, $a, $b)`: the same for num/den.

### `isolate_real_roots`

`isolate_real_roots($c)`: an array reference of `[lo, hi]` intervals, one per root, in increasing order. An interval is (lo, hi].

### `refine_real_roots`

`refine_real_roots($c, $intervals, $tolerance)`: an array reference of hash references with `root` and `width` (unit of x).

### `real_roots`

`real_roots($c)`: the same as `refine_real_roots` for all roots. The width is the bracket that holds the root.

Not in Perl: `sturm_sequence` and `square_free_part`. The C library does not export them, because their results are 128-bit integers.

### `quadratic_roots`

- **In plain words:** Finds both roots of a quadratic, real or complex.
- **Call:** `quadratic_roots($a, $b, $c)`
  Single precision: `quadratic_roots_f32(...)`. It takes the same arguments.
- **Inputs:** `$a`, `$b`, `$c`: numbers. They are the coefficients of `a x^2 + b x + c`. `$a` is not 0.
- **Result:** An array reference of `[re, im]` pairs, one for each root. Unit: the unit of the variable.
- **Errors:**
  - `Math::RiceMath::Roots::Error::InvalidInput` (fields: `reason`). Cause: the leading coefficient is 0, a value is not finite, or too few coefficients. Correct it: Correct the argument that `reason` names.
  - `Math::RiceMath::Roots::Error::IterationLimit` (only `polynomial_roots`). Cause: `max_iter` sweeps were not enough. Correct it: Raise `max_iter`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Roots qw(quadratic_roots);

my $r = quadratic_roots( 1, 0, 1 );
printf "%.1f\n", $_->[1] for sort { $a->[1] <=> $b->[1] } @{$r};
```

```text
-1.0
1.0
```

### `cubic_roots`

- **In plain words:** Finds all three roots of a cubic, real or complex.
- **Call:** `cubic_roots($a, $b, $c, $d)`
  Single precision: `cubic_roots_f32(...)`. It takes the same arguments.
- **Inputs:** `$a`, `$b`, `$c`, `$d`: numbers. They are the coefficients of `a x^3 + b x^2 + c x + d`. `$a` is not 0.
- **Result:** An array reference of `[re, im]` pairs, one for each root. Unit: the unit of the variable.
- **Errors:**
  - `Math::RiceMath::Roots::Error::InvalidInput` (fields: `reason`). Cause: the leading coefficient is 0, a value is not finite, or too few coefficients. Correct it: Correct the argument that `reason` names.
  - `Math::RiceMath::Roots::Error::IterationLimit` (only `polynomial_roots`). Cause: `max_iter` sweeps were not enough. Correct it: Raise `max_iter`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Roots qw(cubic_roots);

my $r = cubic_roots( 1, -6, 11, -6 );
printf "%.6f\n", $_->[0] for sort { $a->[0] <=> $b->[0] } @{$r};
```

```text
1.000000
2.000000
3.000000
```

### `polynomial_roots`

- **In plain words:** Finds all roots of a polynomial of any degree, real and complex. The work memory is handled for you.
- **Call:** `polynomial_roots(\@coefficients, $max_iter)`
  Single precision: `polynomial_roots_f32(...)`. It takes the same arguments.
- **Inputs:** `\@coefficients`: array reference of numbers, constant term first, at least 2 values, the last not 0. `$max_iter`: optional, default 100.
- **Result:** An array reference of `[re, im]` pairs, one for each root. Unit: the unit of the variable. Roots of the conjugate pairs have exactly opposite `im`.
- **Errors:**
  - `Math::RiceMath::Roots::Error::InvalidInput` (fields: `reason`). Cause: the leading coefficient is 0, a value is not finite, or too few coefficients. Correct it: Correct the argument that `reason` names.
  - `Math::RiceMath::Roots::Error::IterationLimit` (only `polynomial_roots`). Cause: `max_iter` sweeps were not enough. Correct it: Raise `max_iter`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Roots qw(polynomial_roots);

my $r = polynomial_roots( [ -2, 0, 1 ] );
printf "%.6f\n", $_->[0] for sort { $a->[0] <=> $b->[0] } @{$r};
```

```text
-1.414214
1.414214
```

### `polynomial_root_errors`

- **In plain words:** Gives a bound for the distance of each root to the nearest true root.
- **Call:** `polynomial_root_errors(\@coefficients, \@roots)`
  Single precision: `polynomial_root_errors_f32(...)`.
- **Inputs:** `\@coefficients` as for `polynomial_roots`. `\@roots`: array reference of `[re, im]`, one for each degree.
- **Result:** An array reference of numbers: a distance bound for each root.
- **Errors:**
  - `Math::RiceMath::Roots::Error::InvalidInput` (fields: `reason`). Cause: the leading coefficient is 0, a value is not finite, or too few coefficients. Correct it: Correct the argument that `reason` names.
  - `Math::RiceMath::Roots::Error::IterationLimit` (only `polynomial_roots`). Cause: `max_iter` sweeps were not enough. Correct it: Raise `max_iter`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Roots qw(polynomial_roots polynomial_root_errors);

my @c = ( -2, 0, 1 );
my $e = polynomial_root_errors( \@c, polynomial_roots( \@c ) );
printf "%d bounds\n", scalar @{$e};
```

```text
2 bounds
```

### `polynomial_roots_work_len`

- **In plain words:** Tells you the work memory size that the C function needs. `polynomial_roots` uses it for you.
- **Call:** `polynomial_roots_work_len($degree)`. It has no `_f32` twin: the count is in elements.
- **Inputs:** `$degree`: integer, 1 or more.
- **Result:** An integer: the number of elements.
- **Errors:** None.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Roots qw(polynomial_roots_work_len);

print polynomial_roots_work_len(4), "\n";
```

```text
15
```

### `default_options`

- **In plain words:** Gives you the standard settings. Use it when you have no special need. You can change one value after that.

- **Call:** `default_options()`
  Single precision: `default_options_f32()`.
- **Inputs:** none
- **Result:** A new hash reference with `xtol` (unit U) = 2e-12, `rtol` (no unit) = 4 times the machine epsilon of the type, and `max_iter` = 100. For f32, the values are rounded to single precision. Pass changed values to a solver as key/value pairs, for example `max_iter => 200`.
- **Errors:** none. It does not fail.
- **Method:** It returns fixed values.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Roots qw(default_options default_options_f32);

my $o = default_options();
printf "%.10g %.10g %d\n", @{$o}{qw(xtol rtol max_iter)};
my $s = default_options_f32();
printf "%.10g %.10g %d\n", @{$s}{qw(xtol rtol max_iter)};
```

```text
2e-12 8.881784197e-16 100
1.999999992e-12 4.768371582e-07 100
```

## Systems of equations

`solve_system($f, \@x0, %options)` finds x with F(x) = 0 for n equations in n unknowns (n from 1 to 50).
`solve_system_with_jacobian($f, $jac, \@x0, %options)` does the same with your own Jacobian.
Single precision twins: `solve_system_f32` and `solve_system_with_jacobian_f32`.

- Inputs: `$f` takes an array reference of n numbers and returns an array reference of n residuals.
  `$jac` returns n*n numbers, row by row (`dF_i/dx_j` at index `i*n+j`). A callback that returns `undef`
  refuses the point. Options: `f_tol`, `x_tol`, `max_evals`, and `scale` and `step` (array references of n numbers above 0).
- Result: a hash reference with `x`, `f` (the residuals at `x`), `stop` (`residual`, `step`, `no_progress`
  or `evaluation_limit`), `residual`, `condition`, `iterations`, `evaluations` and `jacobian_evaluations`.
- Errors: `Math::RiceMath::Roots::Error::InvalidInput` for n outside 1 to 50, a refused point or a bad option.
  A `die` in your callback is kept and thrown again after the C call returns; it never crosses the C call.

### `solve_system`

Finds the root of a system with a difference Jacobian. Twin: `solve_system_f32`.

### `solve_system_f32`

Single precision form of `solve_system`.

### `solve_system_with_jacobian`

Finds the root of a system with your own Jacobian. Twin: `solve_system_with_jacobian_f32`.

### `solve_system_with_jacobian_f32`

Single precision form of `solve_system_with_jacobian`.

### `system_default_options`

Returns the default `f_tol`, `x_tol` and `max_evals`. Twin: `system_default_options_f32`.

### `system_default_options_f32`

Single precision form of `system_default_options`.

### `system_work_len`

`system_work_len($n)` returns `2 n^2 + 11 n` for n from 1 to 50, or 0 for other n. The binding allocates the C work buffer for you.

Example:

```perl
use Math::RiceMath::Roots qw(solve_system);
my $r = solve_system(
    sub { my ($x) = @_; return [ 10 * ( $x->[1] - $x->[0]**2 ), 1 - $x->[0] ]; },
    [ -1.2, 1.0 ] );
printf "root %.6f %.6f\n", @{ $r->{x} };
```

<!-- systems example output -->
```text
root 1.000000 1.000000
```

## Errors

Every error from a solver is an object. Catch it with `eval`, save `$@` at once, and test its class with `isa`. The classes are below `Math::RiceMath::Roots::Error`.

| Class (after `Math::RiceMath::Roots::Error::`) | Accessors |
|---|---|
| `NoSignChange` | `lo`, `hi`, `f_lo`, `f_hi` |
| `NonFiniteValue` | `x`, `value` |
| `InvalidInput` | `reason` |
| `IterationLimit` | `best`, `lo`, `hi`, `iterations`, `evaluations` |
| `LibraryNotFound` | `message` |

- All native errors also have `status`, `status_name` and `message`. The text of the error object is its `message`.
- `LibraryNotFound` happens when the module loads and the library file is missing. Build the C library, or set `RICEMATH_ROOTS_LIB`.
- A search that stops with `IterationLimit` is not a result. `best` is only the best estimate so far.
- A `die` in your callback reaches you with its own string or object. The module saves it, makes the library stop, and throws it after the call.
- An option name that the module does not know is an error with a message.

## Number types

- Perl numbers are double precision. The functions without a suffix use double precision (about 15 decimal digits).
- The `_f32` twins use single precision (about 7 decimal digits). Inputs, options and callback results are rounded to single precision. The results are Perl numbers.
- `default_options_f32` has `rtol` = 4 times the single-precision epsilon.
- Counts cross to the C library as unsigned 32-bit integers. Keep `max_iter` and `max_steps` from 0 to 4294967295.
- `stop` is a string: `exact_zero`, `tolerance` or `no_progress`. `no_progress` means that the two ends of the interval are neighbouring floating-point numbers.
- Your function is your own. The Perl function `exp` can differ in the last bit from the Rust one. With `_f32`, Perl still calculates in double precision and the module rounds the result of your callback.

## Accuracy

The tests compare the Perl results with the Rust results of the library in every bit. They check all solvers, in double and in single precision. The difference is 0 bits.
The Rust results themselves were compared with a slow reference method and with two other well-known solvers. The report checks 204 test problems in double precision and 193 in single precision. The largest error is 0.9992 times the allowed tolerance in double precision and 1.0000 times in single precision. A value of 1 or less means that every error is inside the tolerance.
This is test coverage. It is not a promise for all inputs.

## Release notes

Newest first. Only changes that a Perl user can see are here. [The full CHANGELOG.md](https://github.com/ricemath/ricemath-roots/blob/main/CHANGELOG.md) has all languages.

### Unreleased

- New: `quadratic_roots`, `cubic_roots`, `polynomial_roots`, `polynomial_root_errors` and `polynomial_roots_work_len` (all roots of a polynomial, real or complex).
- The C library gives the details of an error. The Perl module uses them for the fields of the error objects.

### Perl 0.2.0

- The module version is 0.2.0. No change to the functions or their results.

### Perl 0.1.2

- The module version is 0.1.2. No change to the functions or their results.

### Perl 0.1.1

- The Perl module `Math::RiceMath::Roots` is on CPAN. Install it with `cpanm Math::RiceMath::Roots`. To build it from a checkout of this repository instead, follow the build steps above.
- Solvers: `bisect`, `brent`, `toms748`, `chandrupatla`, `itp`, `ridders`, `newton` and `halley`, each with an `_f32` twin.
- `expand_bracket`, `default_options`, and the error classes.

## Help

Ask a question or report a fault on [the issues page](https://github.com/ricemath/ricemath-roots/issues).

## Technical notes

These notes are for people who work on the module. The test `perl/t/20-docs.t` runs each example of this page and compares the output.

### Why FFI::Platypus

Route B of the owner decision uses FFI::Platypus to call the existing
[C library](c-api.md), with no new solver code or Rust dependency. Compared
with XS, FFI::Platypus avoids a compiled Perl extension and its Perl ABI build
step; XS could offer tighter Perl integration but would require that extension
and its build maintenance.

### Setup for maintainers

From the repository root, build the shared C library:

```sh
cargo build --release -p ricemath-roots-capi
```

Install FFI::Platypus 2.x from system packages, or into a local Perl library:

```sh
cpanm --local-lib ~/perl5 FFI::Platypus
```

For a local installation, activate its environment (for example,
`eval "$(perl -I ~/perl5/lib/perl5 -Mlocal::lib)"`), then run:

```sh
perl -Iperl/lib perl/examples/example.pl
```

`-Iperl/lib` makes the source module importable. The default library is
`target/release/libricemath_roots_capi.so` on Linux, or the corresponding
`.dylib` on macOS. Set `RICEMATH_ROOTS_LIB` before loading the module to select
another shared library:

```sh
RICEMATH_ROOTS_LIB=/path/to/libricemath_roots_capi.so perl -Iperl/lib perl/examples/example.pl
```

The module checks that the native version matches the distribution version.
FFI::Platypus is its only runtime dependency outside the Perl standard library.
Test2::V0 is needed only for tests.

### API reference

Import functions explicitly with `use Math::RiceMath::Roots qw(bisect brent);`.
Nothing is exported by default. Unsuffixed functions use f64. Every `_f32` twin
uses f32 at the C boundary: inputs, options and callback outputs round to f32,
and result numbers are returned as Perl scalars. The table lists all exports;
C names in the third column select the matching precision.

| Perl f64 | Perl f32 | C f64 / C f32 | Perl arguments | Result |
|---|---|---|---|---|
| `bisect` | `bisect_f32` | `rm_roots_bisect_detail` / `rm_roots_bisect_detail_f32` | `$f, $a, $b, %opt` | root hash reference |
| `brent` | `brent_f32` | `rm_roots_brent_detail` / `rm_roots_brent_detail_f32` | `$f, $a, $b, %opt` | root hash reference |
| `toms748` | `toms748_f32` | `rm_roots_toms748_detail` / `rm_roots_toms748_detail_f32` | `$f, $a, $b, %opt` | root hash reference |
| `chandrupatla` | `chandrupatla_f32` | `rm_roots_chandrupatla_detail` / `rm_roots_chandrupatla_detail_f32` | `$f, $a, $b, %opt` | root hash reference |
| `itp` | `itp_f32` | `rm_roots_itp_detail` / `rm_roots_itp_detail_f32` | `$f, $a, $b, %opt` | root hash reference |
| `ridders` | `ridders_f32` | `rm_roots_ridders_detail` / `rm_roots_ridders_detail_f32` | `$f, $a, $b, %opt` | root hash reference |
| `newton` | `newton_f32` | `rm_roots_newton_detail` / `rm_roots_newton_detail_f32` | `$f, $a, $b, $x0, %opt` | root hash reference |
| `halley` | `halley_f32` | `rm_roots_halley_detail` / `rm_roots_halley_detail_f32` | `$f, $a, $b, $x0, %opt` | root hash reference |
| `expand_bracket` | `expand_bracket_f32` | `rm_roots_expand_bracket_detail` / `rm_roots_expand_bracket_detail_f32` | `$f, $a, $b, factor => 2, max_steps => 60` | bracket hash reference |
| `quadratic_roots` | `quadratic_roots_f32` | `rm_roots_quadratic` / `rm_roots_quadratic_f32` | `$a, $b, $c` | array reference of `[re, im]` |
| `cubic_roots` | `cubic_roots_f32` | `rm_roots_cubic` / `rm_roots_cubic_f32` | `$a, $b, $c, $d` | array reference of `[re, im]` |
| `polynomial_roots` | `polynomial_roots_f32` | `rm_roots_polynomial` / `rm_roots_polynomial_f32` | `\@coefficients, $max_iter` | array reference of `[re, im]` |
| `polynomial_root_errors` | `polynomial_root_errors_f32` | `rm_roots_polynomial_errors` / `rm_roots_polynomial_errors_f32` | `\@coefficients, \@roots` | array reference of bounds |
| `polynomial_roots_work_len` | none | `rm_roots_polynomial_work_len` | `$degree` | integer |
| `default_options` | `default_options_f32` | `rm_roots_options_default` / `rm_roots_options_default_f32` | none | options hash reference |

A scalar callback is a code reference returning the function value. Newton's
callback returns the list `($value, $d1)`; Halley's returns
`($value, $d1, $d2)`. Each invocation counts as one evaluation, including one
that returns derivatives. Nonfinite derivatives trigger a safeguarded
bisection step. Nonfinite function values raise an error.

Endpoints may be in either order. Solvers need a sign change or an endpoint
zero; continuity and absence of poles inside the interval are the caller's
responsibility. For Newton and Halley, choose `$x0` inside the bracket.
Expansion grows about the centre with `factor > 1`; it finds a bracket to
pass to a solver, rather than a root.

A root hash has `root`, `value`, `lo`, `hi`, `iterations`, `evaluations` and
`stop`. `value` is the function value computed at `root`. The stop strings are
`exact_zero`, `tolerance` and `no_progress`; the last means adjacent floating
point endpoints. A bracket hash has `lo`, `hi`, `f_lo`, `f_hi`, `evaluations`.

The fresh options hashes contain `xtol`, `rtol`, `max_iter`. Defaults are
`2e-12` rounded to the selected type, `4 * EPSILON` of that type, and `100`.
Pass overrides as key/value pairs, such as `bisect($f, 0, 2, max_iter => 200)`.
Tolerance termination tests bracket width `<= xtol + rtol * abs(root)`.
Tolerances must be finite and nonnegative; `max_iter` must be positive.
Counts cross the C boundary as uint32; keep `max_iter` and `max_steps` within
that range. Unknown option names are caller errors and croak with a message.
The expansion options default to `factor => 2, max_steps => 60`.

### Errors in detail

Catch exceptions with `eval`, save `$@` immediately, and test its class with
`->isa`. The five subclasses of `Math::RiceMath::Roots::Error` are:

| Class suffix (under `Math::RiceMath::Roots::Error::`) | Fields/accessors |
|---|---|
| `NoSignChange` | `lo`, `hi`, `f_lo`, `f_hi` |
| `NonFiniteValue` | `x`, `value` |
| `InvalidInput` | `reason` |
| `IterationLimit` | `best`, `lo`, `hi`, `iterations`, `evaluations` |
| `LibraryNotFound` | `message`, naming the selected and default library paths |

Native solver errors also provide `status`, `status_name` and `message`;
stringification returns `message`. Statuses 1 to 4 correspond to the first
four classes above. Other native statuses use the base error class.
`LibraryNotFound` occurs during module loading when the library file is absent;
it has no native solver status. An existing but unloadable library can also
produce an FFI loader error. Iteration-limit fields describe a partial estimate,
not a successful root result.

A `die` in a callback reaches the caller with its original string or exception
object. The wrapper catches it inside the Perl callback, saves the first
exception for that call, returns NaN to C, then rethrows after C returns.
A Perl exception must not unwind through the C library and Rust stack: the
foreign call frames do not support Perl's exception mechanism. Too few callback
return values or nonnumeric values likewise produce a saved caller error.

### Bits

Results are the Rust solver's bits, passed through the C ABI. The native
catalog replay in `perl/t/10-replay.t` checks both precisions, all solvers and
expansion: float bits, brackets, counts, stop reasons and error statuses,
including partial estimates. It also checks the generated fixtures against
the independent route tolerances and replays Perl arithmetic callbacks.

The user's Perl function is the user's: Perl's `exp` uses the host C library,
which can differ in the last bit from Rust's `libm`. Such callbacks can give
different results from the Rust catalog. For f32, Perl callbacks calculate
with Perl numbers and round their outputs to f32 at the boundary; this can
differ from doing every intermediate arithmetic operation in f32.

### Lint and tests

`tools/gate.sh` runs `perl -c` on modules, tests and `Makefile.PL`, and
podchecker on module POD. It runs perlcritic with `perl/.perlcriticrc` at
severity 3 and checks that perltidy with `perl/.perltidyrc` produces no change.
Lint exceptions use `## no critic (Policy::Name) -- reason`.
The gate runs `prove -I perl/lib -r perl/t` with Test2::V0, building the C
library with its test-only catalog feature for the fixture and catalog replay.
The example is executed by `perl/t/20-docs.t`, which checks its source and
output against this document and checks that every export is documented.
Check the example's syntax and style directly with:

```sh
perl -Iperl/lib -c perl/examples/example.pl
perlcritic --profile perl/.perlcriticrc perl/examples/example.pl
perltidy --profile=perl/.perltidyrc -st perl/examples/example.pl
```

`perl/t/21-dist.t` copies the distribution into a system temporary directory,
runs `perl Makefile.PL`, `make distcheck` and `make dist`, and checks for
`Math-RiceMath-Roots-0.2.0.tar.gz`. It skips with a reason if `make` is absent.
The temporary directory is cleaned automatically; no build or tarball is left
in the checkout. Neither command publishes to CPAN.

### Example

The complete script is [perl/examples/example.pl](../perl/examples/example.pl).
It solves `x*x - 2` on `[0, 2]` with bisection, Brent and safeguarded Newton
(with derivative `2*x` and start `1`), expands `[0, 1]` for the same function,
and catches the no-sign-change error for `x*x + 1` on `[-1, 1]`.
The error line has the same text as the matching Python example line.

```perl
#!/usr/bin/env perl
# Copyright (c) 2026 Kevin J. Rice
use strict;
use warnings;
use Carp                  qw(croak);
use Math::RiceMath::Roots qw(bisect brent newton expand_bracket);

my $square = sub { my ($x) = @_; return $x * $x - 2; };
for my $name (qw(bisect brent)) {
    my $solve  = Math::RiceMath::Roots->can($name);
    my $result = $solve->( $square, 0, 2 );
    printf "%s: root=%.12g iterations=%d evaluations=%d stop=%s\n",
        $name, @{$result}{qw(root iterations evaluations stop)};
}
my $result = newton( sub { my ($x) = @_; return ( $x * $x - 2, 2 * $x ); }, 0, 2, 1 );
printf "newton: root=%.12g iterations=%d evaluations=%d stop=%s\n",
    @{$result}{qw(root iterations evaluations stop)};
my $bracket = expand_bracket( $square, 0, 1 );
printf "expand_bracket: lo=%.12g hi=%.12g evaluations=%d\n", @{$bracket}{qw(lo hi evaluations)};
my $ok = eval {
    bisect( sub { my ($x) = @_; return $x * $x + 1; }, -1, 1 );
    1;
};
my $error = $@;
if ( !$ok ) {
    croak $error if !ref($error) || !$error->isa('Math::RiceMath::Roots::Error::NoSignChange');
    printf "bisect: status=%d (%s) f(lo)=%.12g f(hi)=%.12g\n",
        $error->status, $error->status_name, $error->f_lo, $error->f_hi;
}
else { croak 'Expected NoSignChange'; }
```

<!-- expected output of perl/examples/example.pl -->
```text
bisect: root=1.41421356237 iterations=40 evaluations=42 stop=tolerance
brent: root=1.41421356237 iterations=16 evaluations=18 stop=tolerance
newton: root=1.41421356237 iterations=36 evaluations=38 stop=tolerance
expand_bracket: lo=-0.5 hi=1.5 evaluations=4
bisect: status=1 (no_sign_change) f(lo)=2 f(hi)=2
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
