# Java roots

**Languages:** [Rust](https://github.com/ricemath/ricemath-roots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-roots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-roots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-roots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-roots/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-roots/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-roots/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-roots/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-roots/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-roots/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-roots/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-roots/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-roots/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-roots/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-roots/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-roots/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-roots/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-roots/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-roots/blob/main/blood/README.md)

Find where a function gives zero. Supply your function and an interval with a sign change.
The library returns a root, the function value, an interval and evaluation counts.
It uses the C library through Java's Foreign Function and Memory API. It needs Java 22 or newer.

## Install

Until then, build it from the source. Get the [Java sources](https://github.com/ricemath/ricemath-roots/tree/main/java). First build the C library from the root of this repository:

```sh
cargo build --release -p ricemath-roots-capi
```

Compile the Java sources and make a jar:

```sh
mkdir -p classes
javac --release 22 -d classes java/src/main/java/com/ricemath/roots/Roots.java
jar --create --file ricemath-roots.jar -C classes .
```

Put `ricemath-roots.jar` on your class path. Set the system property `ricemath.roots.lib` to the C library file,
and run Java with `--enable-native-access=ALL-UNNAMED`:

```sh
java -Dricemath.roots.lib=$PWD/target/release/libricemath_roots_capi.so \
  --enable-native-access=ALL-UNNAMED -cp ricemath-roots.jar:. Example
```

The native file is `libricemath_roots_capi.so` on Linux,
`libricemath_roots_capi.dylib` on macOS or `ricemath_roots_capi.dll` on Windows.
Use a library built for the architecture of your Java runtime.
There is no JNI, third-party Java package or runtime download.

When the package is on Maven Central, this command installs it:

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-roots</artifactId>
  <version>0.1.2</version>
</dependency>
```

Gradle:

```groovy
implementation 'com.ricemath:ricemath-roots:0.1.2'
```

The jar will hold the C library for each platform, as `native/<os>-<arch>/<file>`:

- `linux-x86_64` and `linux-aarch64`
- `macos-x86_64` and `macos-aarch64`
- `windows-x86_64`

On another platform the loader fails with a message that names the platform and the
property `ricemath.roots.lib`. Set that property to a C library that you built.

The loader tries, in order, the file set by `-Dricemath.roots.lib`, the file set by
`RICEMATH_ROOTS_LIB`, a resource at `/native/<os>-<arch>/` followed by the native file name in the jar,
and `java.library.path`. A packaged resource is extracted to a temporary directory and
removed on exit. The loaded library stays open for the life of the process.
If loading fails, the message names the property and the expected file name.

## Complete example

Save this program as `Example.java`:

```java
import com.ricemath.roots.Roots;

public class Example {
    public static void main(String[] args) {
        var result = Roots.brent(x -> x * x - 2, 0.0, 2.0, Roots.optionsDefault());
        System.out.printf(java.util.Locale.ROOT, "root = %.10f%n", result.root());
    }
}
```

Compile and run it. Replace the path with the path of your C library:

```sh
javac --release 22 -cp classes -d classes Example.java
java --enable-native-access=ALL-UNNAMED -Dricemath.roots.lib=/path/libricemath_roots_capi.so -cp classes Example
```

Output:

```text
root = 1.4142135624
```

## Errors

Every failed C operation throws `Roots.RootsException`. `kind` is an `ErrorKind` enum.
The fields `x`, `value`, `lo`, `hi`, `fLo`, `fHi` and `reason` are the C error detail.
Unused numeric fields are NaN. The exception message includes every field.
An iteration limit gives the best estimate in `x` and the remaining interval in `lo` and `hi`.

```java
try {
    Roots.brent(x -> x * x + 1, -1.0, 1.0, Roots.optionsDefault());
} catch (Roots.RootsException error) {
    System.out.println(error.kind);
    System.out.println(error.lo + " " + error.hi);
}
```

Output:

```text
NO_SIGN_CHANGE
-1.0 1.0
```

A runtime exception or error from your callback stops evaluation. The binding returns
NaN to C, waits for the C call to return and throws the same Java object again.
Callbacks run synchronously on the calling thread. Each solve has its own confined arena.
No callback or argument memory survives the call. Calls from different threads are safe
when your callbacks and their data are safe to use from those threads. Recursive calls are allowed.
Counts are `long` values from 0 to 4294967295; larger or negative counts are rejected in Java.
Null callbacks and options are rejected before entering C.

## Functions

Methods are static members of `Roots`. Each solver has a `double` overload and a `float`
overload. Use `Options` and `Function` for double, or `OptionsF32` and `FloatFunction` for float.
The float overload returns `ResultF32` or `BracketF32`. Use float literals, such as `0.0f`,
when selecting it. Derivative callbacks return `Derivatives` or `DerivativesF32`.
For Newton, set `d2` to zero; Halley uses both derivatives.

Unit U is the unit of input x. Unit V is the unit of your function value.
The library does not choose or convert units. Relative tolerances and counts have no unit.

### bisect

**In plain words:** Finds a root by cutting the interval in half again and again. Use it when you want the simplest and most certain method. It is slow, but it always works on a valid bracket.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. You can give them in any order.
- `options`: the settings (see `optionsDefault()`). `xtol` and `rtol` are finite and at least 0. `maxIter` is a count and is at least 1.

**Result:** The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped.

**It fails when:** `f(a)` and `f(b)` have the same sign and neither is 0; an end is not finite; an option is not valid; `f` returns NaN or infinity; or the search uses `maxIter` iterations before it meets the tolerance.

### brent

**In plain words:** Finds a root in an interval quickly and safely. Use it as your first choice when you have a bracket and no derivative.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. You can give them in any order.
- `options`: the settings (see `optionsDefault()`). `xtol` and `rtol` are finite and at least 0. `maxIter` is a count and is at least 1.

**Result:** The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped.

**It fails when:** `f(a)` and `f(b)` have the same sign and neither is 0; an end is not finite; an option is not valid; `f` returns NaN or infinity; or the search uses `maxIter` iterations before it meets the tolerance.

### toms748

**In plain words:** Finds a root in an interval with few calls of your function. Use it when each call is slow or costly.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. You can give them in any order.
- `options`: the settings (see `optionsDefault()`). `xtol` and `rtol` are finite and at least 0. `maxIter` is a count and is at least 1.

**Result:** The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped.

**It fails when:** `f(a)` and `f(b)` have the same sign and neither is 0; an end is not finite; an option is not valid; `f` returns NaN or infinity; or the search uses `maxIter` iterations before it meets the tolerance.

### chandrupatla

**In plain words:** Finds a root in an interval with a good mix of speed and safety. Use it when you want a method that is quick on smooth functions and still safe on hard ones.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. You can give them in any order.
- `options`: the settings (see `optionsDefault()`). `xtol` and `rtol` are finite and at least 0. `maxIter` is a count and is at least 1.

**Result:** The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped.

**It fails when:** `f(a)` and `f(b)` have the same sign and neither is 0; an end is not finite; an option is not valid; `f` returns NaN or infinity; or the search uses `maxIter` iterations before it meets the tolerance.

### itp

**In plain words:** Finds a root in an interval and bounds the work that it needs. Use it when you want a fast method with a firm limit on the number of steps.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. You can give them in any order.
- `options`: the settings (see `optionsDefault()`). `xtol` and `rtol` are finite and at least 0. `maxIter` is a count and is at least 1.

**Result:** The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped.

**It fails when:** `f(a)` and `f(b)` have the same sign and neither is 0; an end is not finite; an option is not valid; `f` returns NaN or infinity; or the search uses `maxIter` iterations before it meets the tolerance.

### ridders

**In plain words:** Finds a root in an interval with a smooth, steady search. Use it when the function is smooth and you want a simple method that is faster than halving.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. You can give them in any order.
- `options`: the settings (see `optionsDefault()`). `xtol` and `rtol` are finite and at least 0. `maxIter` is a count and is at least 1.

**Result:** The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped.

**It fails when:** `f(a)` and `f(b)` have the same sign and neither is 0; an end is not finite; an option is not valid; `f` returns NaN or infinity; or the search uses `maxIter` iterations before it meets the tolerance.

### newton

**In plain words:** Finds a root when you can also give the slope of the function. Use it when the slope is easy to write and you have a good first guess.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns a `Derivatives` record with `value = f(x)`, `d1 = f'(x)` and `d2 = 0`; the slope `f'(x)` has unit V per U. It must return a finite function value.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. `f` must change sign between them.
- `x0`: the first guess (unit U). It is finite and inside the closed interval.
- `options`: the settings (see `optionsDefault()`). `xtol` and `rtol` are finite and at least 0. `maxIter` is a count and is at least 1.

**Result:** The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped.

**It fails when:** an end or `x0` is not finite; `x0` is outside the interval; an option is not valid; the values at the ends have the same sign and neither is 0; `f` returns a NaN or infinite function value; or the search uses `maxIter` iterations first.

### halley

**In plain words:** Finds a root when you can give the slope and the slope of the slope. Use it when both are easy to write and you want fewer steps.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns a `Derivatives` record with `value = f(x)`, `d1 = f'(x)` and `d2 = f''(x)`; the second derivative has unit V per U squared. It must return a finite function value.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. `f` must change sign between them.
- `x0`: the first guess (unit U). It is finite and inside the closed interval.
- `options`: the settings (see `optionsDefault()`). `xtol` and `rtol` are finite and at least 0. `maxIter` is a count and is at least 1.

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

`optionsDefault()` calls `rm_roots_options_default`. It returns an `Options` record.
`optionsDefaultF32()` calls `rm_roots_options_default_f32` and returns `OptionsF32`.
These methods take no input. The C library supplies the absolute tolerance in U,
the dimensionless relative tolerance and the iteration count.
Create a new options record to choose different tolerances.

### version

`version()` calls `rm_roots_version`. It takes no input and returns the native version string.

### statusName

`statusName(ErrorKind kind)` calls `rm_roots_status_name` and returns its text name.
It accepts an enum, including `OK`, and never exposes a numeric status.

### Real root count and isolation

**In plain words:** These methods count the real roots of a polynomial with whole-number coefficients and find each root.
The coefficients are a `long[]`, constant term first, degree 30 at most. The input has no unit; the roots have the unit of x.

**Call:** `Roots.countRealRoots(c)`, `countPositiveRoots(c)`, `countNegativeRoots(c)`, `signChanges(c)`,
`hasMultipleRoot(c)`, `rootBound(c)`, `countRealRootsRational(num, den)`, `countRealRootsIn(c, aNum, aDen, bNum, bDen)`,
`countRealRootsInRational(num, den, aNum, aDen, bNum, bDen)`, `isolateRealRoots(c)`, `refineRealRoots(c, intervals, tolerance)`
and `realRoots(c)`. The counts return `int`. `isolateRealRoots` returns `Interval[]`; an interval is `(lo, hi]`.
`refineRealRoots` and `realRoots` return `RefinedRoot[]` (`root`, `width`).

**It fails when:** the input is not valid (an empty array or a degree above 30): `ErrorKind.INVALID_INPUT`.
When the exact arithmetic overflows, the kind is `ErrorKind.OVERFLOW` (status 8). A count is never wrong.

```java-snippet
System.out.println(Roots.countRealRoots(new long[] {1, -3, 0, 1}));
System.out.println(Roots.realRoots(new long[] {1, -3, 0, 1})[0].root());
```

Output (`SturmTest` checks the count 3 and the first root within 1e-9):

```text-output
3
-1.8793852415718166
```

### quadratic

**In plain words:** Finds both roots of `a x^2 + b x + c`, real or complex. Use `quadratic(double a, double b, double c)`. The `float` overload takes float values.

**Inputs:** `a`, `b` and `c` are finite numbers with no unit; `a` is not 0.

**Result:** An array of 2 `Roots.Complex` (or `ComplexF32`) records with `re` and `im`.

**It fails when:** `a` is 0 or an input is not finite. The method throws `RootsException` with kind `INVALID_INPUT`.

### cubic

**In plain words:** Finds the 3 roots of `a x^3 + b x^2 + c x + d`, real or complex. Use `cubic(a, b, c, d)`.

**Inputs:** `a`, `b`, `c` and `d` are finite numbers with no unit; `a` is not 0.

**Result:** An array of 3 complex records.

**It fails when:** `a` is 0 or an input is not finite.

### polynomial

**In plain words:** Finds all roots of a polynomial of any degree, real and complex. Use `polynomial(double[] coefficients, long maxIter)`. The `float[]` overload takes float values.

**Inputs:** `coefficients` holds the constant term first, at least 2 finite values, and the last one is not 0. `maxIter` is the largest number of sweeps (a count, 1 or more; 100 is the default).

**Result:** An array of `coefficients.length - 1` complex records. Conjugate roots come as exact pairs.

**It fails when:** an input is not valid (kind `INVALID_INPUT`), or `maxIter` sweeps are not enough (kind `ITERATION_LIMIT`; the best partial estimate is not returned in Java).

### polynomialErrors

**In plain words:** Gives, for each root, a bound of its distance to the nearest true root. Use it after `polynomial`: `polynomialErrors(coefficients, roots)`.

**Inputs:** The same coefficients and the roots from `polynomial`.

**Result:** An array with one bound per root, in the unit of the roots.

**It fails when:** an input is not finite or the lengths do not fit.

### polynomialWorkLen

`polynomialWorkLen(long degree)` returns the length of the work buffer that the C function needs. The Java methods allocate it for you.

Example of `polynomial`:

```java
Roots.Complex[] r = Roots.polynomial(new double[] {-2.0, 0.0, 1.0}, 100);
double lo = Math.min(r[0].re(), r[1].re()), hi = Math.max(r[0].re(), r[1].re());
System.out.printf("%.6f %.6f%n", lo, hi);
```

Output:

```text
-1.414214 1.414214
```

### Detail methods

`bisectDetail`, `brentDetail`, `toms748Detail`, `chandrupatlaDetail`, `itpDetail`,
`riddersDetail`, `newtonDetail`, `halleyDetail` and `expandBracketDetail` have the
same arguments and results as their corresponding methods. Each has both precisions.
Both spellings use the C `_detail` entry points so every failure includes error data.

## Systems of equations

`solveSystem(f, x0, options)` finds x with F(x) = 0 for n equations in n unknowns (n from 1 to 50).
`solveSystemWithJacobian(f, jac, x0, options)` does the same with your own Jacobian.
Both have a float overload (`SystemFunctionF32`, `float[]`, `SystemOptionsF32`).
`systemOptionsDefault()` and `systemOptionsDefaultF32()` give the default options.
`systemWorkLen(n)` gives the size of the C work buffer (the binding allocates it for you).

- Input: a function `(x, out) -> boolean`, a start point `x0` in your units, options
  (`fTol` for the residual, `xTol` for the step, `maxEvals`, and null or n values of `scale` and `step`).
- The function writes n residuals to `out` (for the Jacobian, n*n values row by row,
  `out[i*n+j]` = dF_i/dx_j). It returns `false` when the point is not allowed.
- Result: `SystemRoot` with the root `x`, the residual `f` there, `stop` (`RESIDUAL`, `STEP`,
  `NO_PROGRESS` or `EVALUATION_LIMIT`), `residual`, `condition` and the counters.
- Errors: `RootsException` with kind `INVALID_INPUT` for n outside 1 to 50, a refused point or a bad option,
  and `NON_FINITE_VALUE` for a NaN residual at the start. An exception in your function is kept and
  thrown again after the C call returns; it never crosses the C call.

```java
import com.ricemath.roots.Roots;
public class SystemExample {
    public static void main(String[] args) {
        var r = Roots.solveSystem((x, out) -> { out[0] = 10 * (x[1] - x[0] * x[0]); out[1] = 1 - x[0]; return true; },
                new double[] {-1.2, 1.0}, Roots.systemOptionsDefault());
        System.out.printf("%.6f %.6f%n", r.x()[0], r.x()[1]);
    }
}
```

Output:

```text
1.000000 1.000000
```

## C header coverage

Every function in the C header has a Java method.
The `_f32` solver functions map to float overloads. The default-options functions
use separate method names because Java cannot overload by return type.

Not in this language: attach_derivative, sturm_sequence, square_free_part

The C header has no `attach_derivative` function, dual-number type or slice argument. It has no `sturm_sequence` or `square_free_part` either: their results are 128-bit integers, which the C ABI does not carry.

## Release notes

- 0.1.2: Java 22 FFM binding for eight solvers, bracket expansion, default options,
  error details, status names and the native version. Both float precisions are supported.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
