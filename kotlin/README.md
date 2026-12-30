# Kotlin roots

**Languages:** [Rust](https://github.com/ricemath/ricemath-roots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-roots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-roots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-roots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-roots/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-roots/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-roots/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-roots/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-roots/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-roots/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-roots/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-roots/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-roots/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-roots/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-roots/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-roots/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-roots/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-roots/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-roots/blob/main/blood/README.md)

Find where a function gives zero. Supply your function and an interval with a sign change.
The library returns a root, the function value, an interval and evaluation counts.
This Kotlin package is a thin layer over the Java package. It has named and default arguments, trailing lambdas for your
function, data classes for results and one sealed class for errors. All calculation is done by the C library.

**Where it runs:** this package is for the desktop and server JVM, Java 22 or later. It does not run on Android,
because the Foreign Function API that it uses does not exist there. An Android package is a later step.

## Install

The package is built from the source folder. You need Java 22 or later and `kotlinc` (Kotlin 2.x).
Get the [Kotlin sources](https://github.com/ricemath/ricemath-roots/tree/main/kotlin), the Java sources in the `java` folder of the
same repository, and the C library for your operating system. The native file is `libricemath_roots_capi.so` on Linux,
`libricemath_roots_capi.dylib` on macOS or `ricemath_roots_capi.dll` on Windows. Use a library built for the architecture of your Java runtime.

```sh
mkdir -p classes
javac --release 22 -d classes java/src/main/java/com/ricemath/roots/*.java
kotlinc -jvm-target 22 -cp classes -d classes kotlin/src/main/kotlin/com/ricemath/roots/kotlin/*.kt
```

Put `classes` and the Kotlin standard library on the class path of your program, and run it with
`--enable-native-access=ALL-UNNAMED -Dricemath.roots.lib=/path/libricemath_roots_capi.so`.
You can also set the file with the environment variable `RICEMATH_ROOTS_LIB`.
There is no JNI, no third-party package and no download at run time.

## Complete example

Save this program as `Example.kt`:

```kotlin
import com.ricemath.roots.kotlin.brent

fun main() {
    val result = brent(0.0, 2.0) { x -> x * x - 2 }
    println("root = %.10f".format(java.util.Locale.ROOT, result.root))
}
```

Compile and run it. Replace the paths with the paths of your files:

```sh
kotlinc -cp classes -d out Example.kt
java --enable-native-access=ALL-UNNAMED -Dricemath.roots.lib=/path/libricemath_roots_capi.so \
  -cp classes:out:/path/kotlin-stdlib.jar ExampleKt
```

Output:

```text
root = 1.4142135624
```

## Errors

A call that the library rejects throws `RootsError`. It is a sealed class with one subclass for each kind of error:
`NoSignChange`, `NonFiniteValue`, `InvalidInput`, `IterationLimit`, `NullPointer`, `Panic` and `UnknownError`.
A `when` over these classes needs no `else` branch. The fields are `kind`, `x`, `value`, `lo`, `hi`, `fLo`, `fHi` and `reason`.
Unused numeric fields are NaN. An iteration limit gives the best estimate in `x` and the remaining interval in `lo` and `hi`.
The process does not stop: catch the error and go on. A fault that your own function throws is not changed. It passes through as it is.

```kotlin
import com.ricemath.roots.kotlin.RootsError
import com.ricemath.roots.kotlin.brent

fun main() {
    try {
        brent(-1.0, 1.0) { x -> x * x + 1 }
    } catch (error: RootsError) {
        when (error) {
            is RootsError.NoSignChange -> println("no sign change in ${error.lo} to ${error.hi}")
            else -> println(error.kind)
        }
    }
}
```

Output:

```text
no sign change in -1.0 to 1.0
```

## Functions

Unit U is the unit of input x. Unit V is the unit of your function value.
The library does not choose or convert units. Relative tolerances and counts have no unit.

Each solver takes the interval `a` and `b`, then `options` (default: `optionsDefault()`), then `detail` (default: false), and your function as the last
argument, so that you can write it after the brackets. The single precision form has the same name with the ending `F32`, for example `brentF32`,
and uses `Float`, `SolveOptionsF32`, `SlopesF32` and `RootResultF32`. Set `detail = true` to use the native `_detail` entry point.
Results are data classes: `RootResult` and `BracketResult`.

### bisect

**In plain words:** Finds a root by cutting the interval in half again and again. Use it when you want the simplest and most certain method. It is slow, but it always works on a valid bracket.

**Inputs:**
- `a` and `b`: the two ends of the interval (unit U). Both are finite. You can give them in any order.
- `options`: the settings of type `SolveOptions` (see `optionsDefault()`). `xtol` and `rtol` are finite and at least 0. `maxIter` is a count and is at least 1.
- `f`: your function, a lambda that takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.

**Result:** A `RootResult`: the root (unit U), the function value there (unit V), the final interval `lo` and `hi`, the number of iterations, the number of calls of `f`, and `stop`, the reason that the search stopped.

**It fails when:** `f(a)` and `f(b)` have the same sign and neither is 0; an end is not finite; an option is not valid; `f` returns NaN or infinity; or the search uses `maxIter` iterations before it meets the tolerance.

### brent

**In plain words:** Finds a root in an interval quickly and safely. Use it as your first choice when you have a bracket and no derivative.

**Inputs:**
- `a` and `b`: the two ends of the interval (unit U). Both are finite. You can give them in any order.
- `options`: the settings of type `SolveOptions` (see `optionsDefault()`). `xtol` and `rtol` are finite and at least 0. `maxIter` is a count and is at least 1.
- `f`: your function, a lambda that takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.

**Result:** A `RootResult`: the root (unit U), the function value there (unit V), the final interval `lo` and `hi`, the number of iterations, the number of calls of `f`, and `stop`, the reason that the search stopped.

**It fails when:** `f(a)` and `f(b)` have the same sign and neither is 0; an end is not finite; an option is not valid; `f` returns NaN or infinity; or the search uses `maxIter` iterations before it meets the tolerance.

### toms748

**In plain words:** Finds a root in an interval with few calls of your function. Use it when each call is slow or costly.

**Inputs:**
- `a` and `b`: the two ends of the interval (unit U). Both are finite. You can give them in any order.
- `options`: the settings of type `SolveOptions` (see `optionsDefault()`). `xtol` and `rtol` are finite and at least 0. `maxIter` is a count and is at least 1.
- `f`: your function, a lambda that takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.

**Result:** A `RootResult`: the root (unit U), the function value there (unit V), the final interval `lo` and `hi`, the number of iterations, the number of calls of `f`, and `stop`, the reason that the search stopped.

**It fails when:** `f(a)` and `f(b)` have the same sign and neither is 0; an end is not finite; an option is not valid; `f` returns NaN or infinity; or the search uses `maxIter` iterations before it meets the tolerance.

### chandrupatla

**In plain words:** Finds a root in an interval with a good mix of speed and safety. Use it when you want a method that is quick on smooth functions and still safe on hard ones.

**Inputs:**
- `a` and `b`: the two ends of the interval (unit U). Both are finite. You can give them in any order.
- `options`: the settings of type `SolveOptions` (see `optionsDefault()`). `xtol` and `rtol` are finite and at least 0. `maxIter` is a count and is at least 1.
- `f`: your function, a lambda that takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.

**Result:** A `RootResult`: the root (unit U), the function value there (unit V), the final interval `lo` and `hi`, the number of iterations, the number of calls of `f`, and `stop`, the reason that the search stopped.

**It fails when:** `f(a)` and `f(b)` have the same sign and neither is 0; an end is not finite; an option is not valid; `f` returns NaN or infinity; or the search uses `maxIter` iterations before it meets the tolerance.

### itp

**In plain words:** Finds a root in an interval and bounds the work that it needs. Use it when you want a fast method with a firm limit on the number of steps.

**Inputs:**
- `a` and `b`: the two ends of the interval (unit U). Both are finite. You can give them in any order.
- `options`: the settings of type `SolveOptions` (see `optionsDefault()`). `xtol` and `rtol` are finite and at least 0. `maxIter` is a count and is at least 1.
- `f`: your function, a lambda that takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.

**Result:** A `RootResult`: the root (unit U), the function value there (unit V), the final interval `lo` and `hi`, the number of iterations, the number of calls of `f`, and `stop`, the reason that the search stopped.

**It fails when:** `f(a)` and `f(b)` have the same sign and neither is 0; an end is not finite; an option is not valid; `f` returns NaN or infinity; or the search uses `maxIter` iterations before it meets the tolerance.

### ridders

**In plain words:** Finds a root in an interval with a smooth, steady search. Use it when the function is smooth and you want a simple method that is faster than halving.

**Inputs:**
- `a` and `b`: the two ends of the interval (unit U). Both are finite. You can give them in any order.
- `options`: the settings of type `SolveOptions` (see `optionsDefault()`). `xtol` and `rtol` are finite and at least 0. `maxIter` is a count and is at least 1.
- `f`: your function, a lambda that takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.

**Result:** A `RootResult`: the root (unit U), the function value there (unit V), the final interval `lo` and `hi`, the number of iterations, the number of calls of `f`, and `stop`, the reason that the search stopped.

**It fails when:** `f(a)` and `f(b)` have the same sign and neither is 0; an end is not finite; an option is not valid; `f` returns NaN or infinity; or the search uses `maxIter` iterations before it meets the tolerance.

### newton

**In plain words:** Finds a root when you can also give the slope of the function. Use it when the slope is easy to write and you have a good first guess.

**Inputs:**
- `a` and `b`: the two ends of the interval (unit U). Both are finite. `f` must change sign between them.
- `x0`: the first guess (unit U). It is finite and inside the closed interval.
- `options`: the settings of type `SolveOptions` (see `optionsDefault()`). `xtol` and `rtol` are finite and at least 0. `maxIter` is a count and is at least 1.
- `f`: your function, a lambda that takes `x` (unit U) and returns `Slopes(value, d1)` with `value = f(x)` and `d1 = f'(x)`; the slope `f'(x)` has unit V per U. The second derivative `d2` defaults to 0. It must return a finite function value.

**Result:** A `RootResult`: the root (unit U), the function value there (unit V), the final interval `lo` and `hi`, the number of iterations, the number of calls of `f`, and `stop`, the reason that the search stopped.

**It fails when:** an end or `x0` is not finite; `x0` is outside the interval; an option is not valid; the values at the ends have the same sign and neither is 0; `f` returns a NaN or infinite function value; or the search uses `maxIter` iterations first.

### halley

**In plain words:** Finds a root when you can give the slope and the slope of the slope. Use it when both are easy to write and you want fewer steps.

**Inputs:**
- `a` and `b`: the two ends of the interval (unit U). Both are finite. `f` must change sign between them.
- `x0`: the first guess (unit U). It is finite and inside the closed interval.
- `options`: the settings of type `SolveOptions` (see `optionsDefault()`). `xtol` and `rtol` are finite and at least 0. `maxIter` is a count and is at least 1.
- `f`: your function, a lambda that takes `x` (unit U) and returns `Slopes(value, d1, d2)` with `value = f(x)`, `d1 = f'(x)` and `d2 = f''(x)`; the second derivative has unit V per U squared. It must return a finite function value.

**Result:** A `RootResult`: the root (unit U), the function value there (unit V), the final interval `lo` and `hi`, the number of iterations, the number of calls of `f`, and `stop`, the reason that the search stopped.

**It fails when:** an end or `x0` is not finite; `x0` is outside the interval; an option is not valid; the values at the ends have the same sign and neither is 0; `f` returns a NaN or infinite function value; or the search uses `maxIter` iterations first.

### expandBracket

**In plain words:** Looks for an interval with a sign change when you only know a place to start. It makes the interval wider again and again, around the same centre. Use it before `brent` or `bisect`.

**Inputs:**
- `a` and `b`: the start interval (unit U). Both are finite. You can give them in any order.
- `factor`: how much the width grows at each step (default 2.0). It is dimensionless, finite and greater than 1. A value of 2 doubles the width.
- `maxSteps`: the largest number of widening steps (default 60). It is a count. It can be 0, and then the function only checks the start interval.
- `f`: your function, a lambda that takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.

**Result:** A `BracketResult`: the ends `lo` and `hi` (unit U), the values `fLo` and `fHi` (unit V), and the number of calls of `f`. Give `lo` and `hi` to a solver.

**It fails when:** `factor` is not finite or is not greater than 1; an end is not finite (also after a widening that overflows); `f` returns NaN or infinity; or no zero and no sign change appear within `maxSteps`.

### optionsDefault

`optionsDefault()` returns a `SolveOptions` data class with the absolute tolerance in U, the dimensionless
relative tolerance and the iteration count that the C library supplies. `optionsDefaultF32()` does the same for `SolveOptionsF32`.
Use `copy(xtol = 1e-12)` to choose a different tolerance.

### version

`version()` takes no input and returns the version text of the native library.

### statusName

`statusName(kind)` takes a `Roots.ErrorKind` of the Java package and returns its text name from the native library.

## Systems of equations

A system has n equations in n unknowns (n from 1 to 50). Unit U is the unit of each unknown and unit V is the unit of each residual.
The functions below take the start point `x0` (a `DoubleArray` of n values), then `options` (default: `systemOptionsDefault()`),
then your lambdas as the last arguments. A lambda reads `x`, writes its output into its second argument and returns `true`,
or `false` to refuse the point. The single precision forms end in `F32` and use `FloatArray`, `SystemOptionsF32` and `SystemResultF32`.
Results are data classes. A fault that your lambda throws stops the solve and reaches you unchanged; the process goes on.

### systemWorkLen

**In plain words:** Gives the size of the work area that the native solver needs for n unknowns.

**Inputs:** `n`: the number of unknowns, an `Int` from 0 to 50.

**Result:** A `Long`: the number of values of work area. It is 0 for n = 0. For n = 2 it is 30.

**It fails when:** it does not fail.

### systemOptionsDefault

**In plain words:** Gives the default settings of a system search. `systemOptionsDefaultF32()` does the same in single precision.

**Inputs:** none.

**Result:** A `SystemOptions` data class: `fTol` (unit V), `xTol` (unit U), `maxEvals` (a count) and `scale` and `step`, which are null.
Use `copy(fTol = 1e-12)` to choose a different tolerance.

**It fails when:** it does not fail.

### solveSystem

**In plain words:** Finds x with F(x) = 0 from a start point. The Jacobian is found by differences. Use it when you have no derivatives.

**Inputs:**
- `x0`: the start point, n values (unit U), with n from 1 to 50.
- `options`: a `SystemOptions`. `fTol` and `xTol` are finite and at least 0, `maxEvals` is at least 1, `scale` and `step` are null or hold n values above 0.
- `f`: your lambda `(x, out) -> Boolean`. It reads `x` (unit U), writes n residuals (unit V) into `out` and returns `true`.

**Result:** A `SystemResult`: the root `x` (unit U), the residuals `f` there (unit V), `stop` (`RESIDUAL`, `STEP`, `NO_PROGRESS` or `EVALUATION_LIMIT`),
the largest residual, a condition estimate of the Jacobian, and the counts `iterations`, `evaluations` and `jacobianEvaluations`.

**It fails when:** `RootsError.InvalidInput` for a start point of length 0 or more than 50, an option that is not valid, or a lambda that returns `false`.
An exception of your lambda is not changed.

### solveSystemWithJacobian

**In plain words:** The same as `solveSystem`, with the Jacobian that you give. It needs fewer calls of `f`.

**Inputs:** the inputs of `solveSystem`, and `jac`: a lambda that writes the n*n Jacobian row by row, `out[i*n+j]` is the derivative of equation i by unknown j.

**Result:** A `SystemResult`, as for `solveSystem`.

**It fails when:** the same as `solveSystem`.

Example with two equations, x*x + y*y = 4 and x*y = 1:

```kotlin
import com.ricemath.roots.kotlin.solveSystem
import com.ricemath.roots.kotlin.solveSystemWithJacobian

fun main() {
    val f = { x: DoubleArray, out: DoubleArray ->
        out[0] = x[0] * x[0] + x[1] * x[1] - 4.0
        out[1] = x[0] * x[1] - 1.0
        true
    }
    val jac = { x: DoubleArray, out: DoubleArray ->
        out[0] = 2 * x[0]; out[1] = 2 * x[1]; out[2] = x[1]; out[3] = x[0]
        true
    }
    val plain = solveSystem(doubleArrayOf(2.0, 0.5), f = f)
    val with = solveSystemWithJacobian(doubleArrayOf(2.0, 0.5), jac = jac, f = f)
    println("x = %.6f, y = %.6f".format(java.util.Locale.ROOT, plain.x[0], plain.x[1]))
    println("x = %.6f, y = %.6f".format(java.util.Locale.ROOT, with.x[0], with.x[1]))
}
```

Output:

```text
x = 1.931852, y = 0.517638
x = 1.931852, y = 0.517638
```

The `F32` forms are `systemOptionsDefaultF32`, `solveSystemF32` and `solveSystemWithJacobianF32`.

## C header coverage

Every function in the C header has a Kotlin function, except the functions for the roots of a polynomial. The table in [docs/language-coverage.md](../docs/language-coverage.md) lists each one with its reason.
The `_f32` functions end in `F32`. The `_detail` functions are called with `detail = true`.

Not in this language: attach_derivative

The C header has no `attach_derivative` function, dual-number type or slice argument.

## Real root count and isolation

The Kotlin binding does not offer these functions yet. Only the C and C# bindings have them now.

Excluded: `rm_roots_count_real_roots` — not bound in Kotlin yet; use the C or C# binding.

Excluded: `rm_roots_count_positive_roots` — not bound in Kotlin yet; use the C or C# binding.

Excluded: `rm_roots_count_negative_roots` — not bound in Kotlin yet; use the C or C# binding.

Excluded: `rm_roots_has_multiple_root` — not bound in Kotlin yet; use the C or C# binding.

Excluded: `rm_roots_sign_changes` — not bound in Kotlin yet; use the C or C# binding.

Excluded: `rm_roots_root_bound` — not bound in Kotlin yet; use the C or C# binding.

Excluded: `rm_roots_count_real_roots_rational` — not bound in Kotlin yet; use the C or C# binding.

Excluded: `rm_roots_count_real_roots_in` — not bound in Kotlin yet; use the C or C# binding.

Excluded: `rm_roots_count_real_roots_in_rational` — not bound in Kotlin yet; use the C or C# binding.

Excluded: `rm_roots_isolate_real_roots` — not bound in Kotlin yet; use the C or C# binding.

Excluded: `rm_roots_refine_real_roots` — not bound in Kotlin yet; use the C or C# binding.

Excluded: `rm_roots_real_roots` — not bound in Kotlin yet; use the C or C# binding.

## Release notes

- 0.1.2: Kotlin package over the Java package for the desktop and server JVM (Java 22 or later). Eight solvers,
  bracket expansion, default options, error classes, status names and the native version. Both precisions are supported.
  It does not run on Android.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
