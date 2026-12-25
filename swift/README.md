# Swift roots

**Languages:** [Rust](https://github.com/ricemath/ricemath-roots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-roots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-roots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-roots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-roots/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-roots/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-roots/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-roots/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-roots/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-roots/blob/main/kotlin/README.md) | [Fortran (under construction)](https://github.com/ricemath/ricemath-roots/blob/main/docs/pages/under-construction.md#fortran) | [COBOL](https://github.com/ricemath/ricemath-roots/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-roots/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-roots/blob/main/csharp/README.md) | [Excel (under construction)](https://github.com/ricemath/ricemath-roots/blob/main/docs/pages/under-construction.md#excel) | [PHP](https://github.com/ricemath/ricemath-roots/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-roots/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-roots/blob/main/vb/README.md)

Find where a function gives zero. Supply your function and an interval with a sign change.
The library returns a root, the function value, an interval and evaluation counts.
It calls the C library from Swift 6 with functions that throw, closures for your function, `Double` and `Float`.
This page covers Swift on Linux. The parts for iPhone and Mac (XCFramework and Simulator) wait for a Mac and are not in this release.

## Install

Build the C library first. It is the Rust crate `ricemath-roots-capi` in the `capi` folder:

```sh
cargo build --release -p ricemath-roots-capi
```

Then add the package `swift/` to your `Package.swift` as a path dependency:

```swift
.package(path: "ricemath-roots/swift")
```

and give the product `RiceMathRoots` to your target. The package links the C library `ricemath_roots_capi`.
Tell the linker where it is, and the program where to load it at run time:

```sh
swift build -Xlinker -L/path/to/target/release -Xlinker -rpath -Xlinker /path/to/target/release
```

The package has no other dependency. It needs Swift 6.0 or newer.

## Complete example

Save this program as `Sources/main.swift` in a package that depends on `RiceMathRoots`:

```swift
import Foundation
import RiceMathRoots

let result = try brent({ (x: Double) in x * x - 2 }, 0, 2)
print("root = \(String(format: "%.10f", result.root))")
```

Run it with `swift run`. Output:

```text
root = 1.4142135624
```

## Errors

Every failed call throws `RootsError`, an enum. Its cases carry the fields of the C error detail:

- `noSignChange(lo:hi:fLo:fHi:)`: the interval has no sign change.
- `nonFiniteValue(x:value:)`: your function gave NaN or infinity.
- `invalidInput(reason:)`: an input or an option is not valid; `reason` says which.
- `iterationLimit(best:lo:hi:)`: the search used all its iterations; `best` is the best estimate.
- `nullPointer`, `panic` and `unknown(status:)`: errors of the C library that you should not see.

`error.kind` is the name that the C library gives to the kind, and `error.description` gives the fields.

```swift
do {
    _ = try brent({ (x: Double) in x * x + 1 }, -1, 1)
} catch {
    print(error)
}
```

Output:

```text
no_sign_change: lo=-1.0 hi=1.0 fLo=2.0 fHi=2.0
```

An error thrown by your own closure stops the solve. The binding returns NaN to C, waits for the C call
to end and throws the same error again in Swift. A Swift error never crosses the C call.
`RootsError`, `RootsOptions`, `RootsResult` and `RootsBracket` are value types and are `Sendable`.
Calls from different threads are safe when your closures are safe to use from those threads.

## Functions

The functions are free functions of the module `RiceMathRoots`. Each is generic over `T`, which is `Double` or `Float`.
Every solver takes `options` as an optional last argument; use `RootsOptions<T>` to choose other settings.
`defaultOptions(for: Double.self)` returns the default options of the C library.
`version()` returns the version text of the C library and `statusName(_:)` the name of a status code.

Unit U is the unit of input x. Unit V is the unit of your function value.
The library does not choose or convert units. Relative tolerances and counts have no unit.

### bisect

**In plain words:** Finds a root by cutting the interval in half again and again. Use it when you want the simplest and most certain method. It is slow, but it always works on a valid bracket.

**Call:** `bisect(f, a, b, options: nil)`. `T` is `Double` or `Float`. It returns `RootsResult<T>`.

**Result:** The root (unit U) in `root`, the function value there (unit V) in `value`, the final interval in `lo` and `hi`, the count `iterations`, the count `evaluations` of calls of `f`, and the reason `stop` that the search stopped, as a `RootsResult`.

**It fails when:** the interval has no sign change, an end or a value is not finite, an option is not valid, or the search uses all its iterations. It throws `RootsError`.

### brent

**In plain words:** Finds a root in an interval quickly and safely. Use it as your first choice when you have a bracket and no derivative.

**Call:** `brent(f, a, b, options: nil)`. `T` is `Double` or `Float`. It returns `RootsResult<T>`.

**Result:** The root (unit U) in `root`, the function value there (unit V) in `value`, the final interval in `lo` and `hi`, the count `iterations`, the count `evaluations` of calls of `f`, and the reason `stop` that the search stopped, as a `RootsResult`.

**It fails when:** the interval has no sign change, an end or a value is not finite, an option is not valid, or the search uses all its iterations. It throws `RootsError`.

### toms748

**In plain words:** Finds a root in an interval with few calls of your function. Use it when each call is slow or costly.

**Call:** `toms748(f, a, b, options: nil)`. `T` is `Double` or `Float`. It returns `RootsResult<T>`.

**Result:** The root (unit U) in `root`, the function value there (unit V) in `value`, the final interval in `lo` and `hi`, the count `iterations`, the count `evaluations` of calls of `f`, and the reason `stop` that the search stopped, as a `RootsResult`.

**It fails when:** the interval has no sign change, an end or a value is not finite, an option is not valid, or the search uses all its iterations. It throws `RootsError`.

### chandrupatla

**In plain words:** Finds a root in an interval with a good mix of speed and safety. Use it when you want a method that is quick on smooth functions and still safe on hard ones.

**Call:** `chandrupatla(f, a, b, options: nil)`. `T` is `Double` or `Float`. It returns `RootsResult<T>`.

**Result:** The root (unit U) in `root`, the function value there (unit V) in `value`, the final interval in `lo` and `hi`, the count `iterations`, the count `evaluations` of calls of `f`, and the reason `stop` that the search stopped, as a `RootsResult`.

**It fails when:** the interval has no sign change, an end or a value is not finite, an option is not valid, or the search uses all its iterations. It throws `RootsError`.

### itp

**In plain words:** Finds a root in an interval and bounds the work that it needs. Use it when you want a fast method with a firm limit on the number of steps.

**Call:** `itp(f, a, b, options: nil)`. `T` is `Double` or `Float`. It returns `RootsResult<T>`.

**Result:** The root (unit U) in `root`, the function value there (unit V) in `value`, the final interval in `lo` and `hi`, the count `iterations`, the count `evaluations` of calls of `f`, and the reason `stop` that the search stopped, as a `RootsResult`.

**It fails when:** the interval has no sign change, an end or a value is not finite, an option is not valid, or the search uses all its iterations. It throws `RootsError`.

### ridders

**In plain words:** Finds a root in an interval with a smooth, steady search. Use it when the function is smooth and you want a simple method that is faster than halving.

**Call:** `ridders(f, a, b, options: nil)`. `T` is `Double` or `Float`. It returns `RootsResult<T>`.

**Result:** The root (unit U) in `root`, the function value there (unit V) in `value`, the final interval in `lo` and `hi`, the count `iterations`, the count `evaluations` of calls of `f`, and the reason `stop` that the search stopped, as a `RootsResult`.

**It fails when:** the interval has no sign change, an end or a value is not finite, an option is not valid, or the search uses all its iterations. It throws `RootsError`.

### newton

**In plain words:** Finds a root when you can also give the slope of the function. Use it when the slope is easy to write and you have a good first guess.

**Call:** `newton(f, a, b, x0, options: nil)`. `T` is `Double` or `Float`. It returns `RootsResult<T>`.

`f` takes `x` and returns the tuple `(value, derivative)`.

**Result:** The root (unit U) in `root`, the function value there (unit V) in `value`, the final interval in `lo` and `hi`, the count `iterations`, the count `evaluations` of calls of `f`, and the reason `stop` that the search stopped, as a `RootsResult`.

**It fails when:** the interval has no sign change, an end or a value is not finite, an option is not valid, or the search uses all its iterations. It throws `RootsError`.

### halley

**In plain words:** Finds a root when you can give the slope and the slope of the slope. Use it when both are easy to write and you want fewer steps.

**Call:** `halley(f, a, b, x0, options: nil)`. `T` is `Double` or `Float`. It returns `RootsResult<T>`.

`f` takes `x` and returns the tuple `(value, firstDerivative, secondDerivative)`.

**Result:** The root (unit U) in `root`, the function value there (unit V) in `value`, the final interval in `lo` and `hi`, the count `iterations`, the count `evaluations` of calls of `f`, and the reason `stop` that the search stopped, as a `RootsResult`.

**It fails when:** the interval has no sign change, an end or a value is not finite, an option is not valid, or the search uses all its iterations. It throws `RootsError`.

### expandBracket

**In plain words:** Looks for an interval with a sign change when you only know a place to start. It makes the interval wider again and again, around the same centre. Use it before `brent` or `bisect`.

**Call:** `expandBracket(f, a, b, factor: 2, maxSteps: 60)`. `T` is `Double` or `Float`. It returns `RootsBracket<T>`.

**Result:** The interval in `lo` and `hi` (unit U), the values `fLo` and `fHi` there (unit V) and the count `evaluations`, as a `RootsBracket`. `factor` grows the interval and `maxSteps` is the most growth steps.

**It fails when:** the interval has no sign change, an end or a value is not finite, an option is not valid, or the search uses all its iterations. It throws `RootsError`.

## C header coverage

Every function of the C header has a function in Swift. A test reads the header and checks this.
The `_f32` functions are the calls with `Float`. The `_detail` functions fill the error detail;
every call uses them, so every failure carries the fields of the C error detail.
`rm_roots_options_default` and `rm_roots_options_default_f32` are `defaultOptions(for:)`.

Not in this language: attach_derivative rm_roots_system_work_len rm_roots_system_options_default rm_roots_system_options_default_f32 rm_roots_solve_system rm_roots_solve_system_f32 rm_roots_solve_system_with_jacobian rm_roots_solve_system_with_jacobian_f32 rm_roots_quadratic rm_roots_quadratic_f32 rm_roots_cubic rm_roots_cubic_f32 rm_roots_polynomial rm_roots_polynomial_f32 rm_roots_polynomial_errors rm_roots_polynomial_errors_f32 rm_roots_polynomial_work_len

The C header has no `attach_derivative` function. The systems of equations are not in this language yet: the page covers the scalar solvers only. The roots of a polynomial are not in this language yet: use the Java package of this repository.

## Source

The source is in the folder [swift/](https://github.com/ricemath/ricemath-roots/blob/main/swift).

## Release notes

- 0.1.2: Swift package for Linux with eight solvers, bracket expansion, default options, error details,
  status names and the native version. Both float precisions are supported. The XCFramework and the
  Simulator wait for a Mac.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
