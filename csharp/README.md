# C# and .NET roots

**Languages:** [Rust](https://github.com/ricemath/ricemath-roots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-roots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-roots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-roots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-roots/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-roots/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-roots/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-roots/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-roots/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-roots/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-roots/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-roots/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-roots/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-roots/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-roots/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-roots/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-roots/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-roots/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-roots/blob/main/blood/README.md)

Find where a function gives zero. Supply your function and an interval with a sign change.
The library returns a root, the function value, an interval and evaluation counts.
It calls the C library from C#, F# and Visual Basic through source-generated P/Invoke. It needs .NET 10 or newer.

## Install

Until then, build it from the source. First build the C library from the root of this repository:

```sh
cargo build --release -p ricemath-roots-capi
```

Build the C# project, then add a reference to it from your project:

```sh
dotnet build csharp/src/RiceMath.Roots.csproj
dotnet add reference csharp/src/RiceMath.Roots.csproj
```

Set the environment variable `RICEMATH_ROOTS_LIB` to the C library file:

```sh
export RICEMATH_ROOTS_LIB=$PWD/target/release/libricemath_roots_capi.so
```

The native file is `libricemath_roots_capi.so` on Linux, `libricemath_roots_capi.dylib` on macOS
or `ricemath_roots_capi.dll` on Windows. Use a library built for the architecture of your runtime.

When the package is on NuGet, this command installs it:

```sh
dotnet add package RiceMath.Roots
```

The package will hold the C library; you will install nothing else. It has no package dependency.
The library will be in `runtimes/<rid>/native/` for these platforms:

- `linux-x64`
- `linux-arm64`
- `osx-x64`
- `osx-arm64`
- `win-x64`

`win-arm64` is not built: no workflow of this repository builds the C library for Windows on Arm.
On that platform build the C library yourself and set `RICEMATH_ROOTS_LIB`.

The loader tries, in order, the file that the environment variable `RICEMATH_ROOTS_LIB` names,
the library in `runtimes/<rid>/native/` next to your program, and the system search.
If loading fails, the message names the variable and the expected file name.

## Complete example

Save this program as `Program.cs` in a project that references `RiceMath.Roots`:

```csharp
using System.Globalization;
using RiceMath.Roots;

var result = Roots.Brent(x => x * x - 2, 0.0, 2.0);
Console.WriteLine(string.Create(CultureInfo.InvariantCulture, $"root = {result.Root:F10}"));
```

Run it with the path of your C library:

```sh
RICEMATH_ROOTS_LIB=/path/libricemath_roots_capi.so dotnet run
```

Output:

```text
root = 1.4142135624
```

### F# example

```fsharp
open System
open RiceMath.Roots

let result = Roots.Brent(Func<float, float>(fun x -> x * x - 2.0), 0.0, 2.0)
printfn "root = %.10f" result.Root
```

### Visual Basic example

```vb
Imports System
Imports RiceMath.Roots

Module Example
    Sub Main()
        Dim result = Roots.Brent(Function(x As Double) x * x - 2.0, 0.0, 2.0)
        Console.WriteLine("root = " & result.Root.ToString("F10", Globalization.CultureInfo.InvariantCulture))
    End Sub
End Module
```

Both print the same line as the C# example.

## Errors

Every failed C operation throws `RootsException`. `Kind` is an `ErrorKind` enum.
The properties `X`, `Value`, `Lo`, `Hi`, `FLo`, `FHi` and `Reason` are the C error detail.
Unused numeric fields are NaN. A status code of the C library never reaches you as a number.
An iteration limit gives the best estimate in `X` and the remaining interval in `Lo` and `Hi`.

```csharp
try
{
    Roots.Brent(x => x * x + 1, -1.0, 1.0);
}
catch (RootsException error)
{
    Console.WriteLine(error.Kind);
    Console.WriteLine($"{error.Lo} {error.Hi}");
}
```

Output:

```text
NoSignChange
-1 1
```

An exception from your callback stops the solve. The binding returns NaN to C, waits for the C call
to end and throws the same exception again in C#. It never crosses the C call.
Calls from different threads are safe when your callbacks are safe to use from those threads.

## Functions

Methods are static members of `Roots`. Each solver has a `double` overload and a `float` overload.
Use `Options` for double or `OptionsF32` for float. A C struct result is a `readonly record struct`
(`Result`, `ResultF32`, `Bracket`, `BracketF32`). Every solver takes `options` as an optional last argument.

Unit U is the unit of input x. Unit V is the unit of your function value.
The library does not choose or convert units. Relative tolerances and counts have no unit.


### Bisect

**In plain words:** Finds a root by cutting the interval in half again and again. Use it when you want the simplest and most certain method. It is slow, but it always works on a valid bracket.

**Call:** `Roots.Bisect(f, a, b, options)`. It returns `Result` (`BracketF32` or `ResultF32` for float).

**Result:** The root (unit U) in `Root`, the function value there (unit V) in `Value`, the final interval in `Lo` and `Hi`, the count `Iterations`, the count `Evaluations` of calls of `f`, and the reason `Stop` that the search stopped.

**It fails when:** the interval has no sign change, an end or a value is not finite, an option is not valid, or the search uses all its iterations. It throws `RootsException`.

### Brent

**In plain words:** Finds a root in an interval quickly and safely. Use it as your first choice when you have a bracket and no derivative.

**Call:** `Roots.Brent(f, a, b, options)`. It returns `Result` (`BracketF32` or `ResultF32` for float).

**Result:** The root (unit U) in `Root`, the function value there (unit V) in `Value`, the final interval in `Lo` and `Hi`, the count `Iterations`, the count `Evaluations` of calls of `f`, and the reason `Stop` that the search stopped.

**It fails when:** the interval has no sign change, an end or a value is not finite, an option is not valid, or the search uses all its iterations. It throws `RootsException`.

### Toms748

**In plain words:** Finds a root in an interval with few calls of your function. Use it when each call is slow or costly.

**Call:** `Roots.Toms748(f, a, b, options)`. It returns `Result` (`BracketF32` or `ResultF32` for float).

**Result:** The root (unit U) in `Root`, the function value there (unit V) in `Value`, the final interval in `Lo` and `Hi`, the count `Iterations`, the count `Evaluations` of calls of `f`, and the reason `Stop` that the search stopped.

**It fails when:** the interval has no sign change, an end or a value is not finite, an option is not valid, or the search uses all its iterations. It throws `RootsException`.

### Chandrupatla

**In plain words:** Finds a root in an interval with a good mix of speed and safety. Use it when you want a method that is quick on smooth functions and still safe on hard ones.

**Call:** `Roots.Chandrupatla(f, a, b, options)`. It returns `Result` (`BracketF32` or `ResultF32` for float).

**Result:** The root (unit U) in `Root`, the function value there (unit V) in `Value`, the final interval in `Lo` and `Hi`, the count `Iterations`, the count `Evaluations` of calls of `f`, and the reason `Stop` that the search stopped.

**It fails when:** the interval has no sign change, an end or a value is not finite, an option is not valid, or the search uses all its iterations. It throws `RootsException`.

### Itp

**In plain words:** Finds a root in an interval and bounds the work that it needs. Use it when you want a fast method with a firm limit on the number of steps.

**Call:** `Roots.Itp(f, a, b, options)`. It returns `Result` (`BracketF32` or `ResultF32` for float).

**Result:** The root (unit U) in `Root`, the function value there (unit V) in `Value`, the final interval in `Lo` and `Hi`, the count `Iterations`, the count `Evaluations` of calls of `f`, and the reason `Stop` that the search stopped.

**It fails when:** the interval has no sign change, an end or a value is not finite, an option is not valid, or the search uses all its iterations. It throws `RootsException`.

### Ridders

**In plain words:** Finds a root in an interval with a smooth, steady search. Use it when the function is smooth and you want a simple method that is faster than halving.

**Call:** `Roots.Ridders(f, a, b, options)`. It returns `Result` (`BracketF32` or `ResultF32` for float).

**Result:** The root (unit U) in `Root`, the function value there (unit V) in `Value`, the final interval in `Lo` and `Hi`, the count `Iterations`, the count `Evaluations` of calls of `f`, and the reason `Stop` that the search stopped.

**It fails when:** the interval has no sign change, an end or a value is not finite, an option is not valid, or the search uses all its iterations. It throws `RootsException`.

### Newton

**In plain words:** Finds a root when you can also give the slope of the function. Use it when the slope is easy to write and you have a good first guess.

**Call:** `Roots.Newton(f, a, b, x0, options)`. It returns `Result` (`BracketF32` or `ResultF32` for float).

`f` returns the value and the first derivative as a tuple.

**Result:** The root (unit U) in `Root`, the function value there (unit V) in `Value`, the final interval in `Lo` and `Hi`, the count `Iterations`, the count `Evaluations` of calls of `f`, and the reason `Stop` that the search stopped.

**It fails when:** the interval has no sign change, an end or a value is not finite, an option is not valid, or the search uses all its iterations. It throws `RootsException`.

### Halley

**In plain words:** Finds a root when you can give the slope and the slope of the slope. Use it when both are easy to write and you want fewer steps.

**Call:** `Roots.Halley(f, a, b, x0, options)`. It returns `Result` (`BracketF32` or `ResultF32` for float).

`f` returns the value, the first derivative and the second derivative as a tuple.

**Result:** The root (unit U) in `Root`, the function value there (unit V) in `Value`, the final interval in `Lo` and `Hi`, the count `Iterations`, the count `Evaluations` of calls of `f`, and the reason `Stop` that the search stopped.

**It fails when:** the interval has no sign change, an end or a value is not finite, an option is not valid, or the search uses all its iterations. It throws `RootsException`.

### ExpandBracket

**In plain words:** Looks for an interval with a sign change when you only know a place to start. It makes the interval wider again and again, around the same centre. Use it before `brent` or `bisect`.

**Call:** `Roots.ExpandBracket(f, a, b, factor, maxSteps)`. It returns `Bracket` (`BracketF32` or `ResultF32` for float).

**Result:** The interval `Lo` and `Hi` (unit U), the values `FLo` and `FHi` there (unit V) and the count `Evaluations`. `factor` grows the interval and `maxSteps` is the most growth steps.

**It fails when:** the interval has no sign change, an end or a value is not finite, an option is not valid, or the search uses all its iterations. It throws `RootsException`.

### OptionsDefault

`Roots.OptionsDefault()` and `Roots.OptionsDefaultF32()` take no input. They return the default `Options` or
`OptionsF32`: the absolute tolerance (unit U), the relative tolerance and the iteration count.
Create a new options value to choose other settings.

### Version

`Roots.Version()` takes no input and returns the version text of the C library.

### StatusName

`Roots.StatusName(ErrorKind kind)` returns the text name that the C library gives to an error kind.

### Real root count and isolation

**In plain words:** These methods count the real roots of a polynomial with whole-number coefficients, and find each root.
The coefficients are a `long[]`, constant term first, degree 30 at most. The input has no unit; the roots have the unit of x.

**Call:** `Roots.CountRealRoots(c)`, `CountPositiveRoots(c)`, `CountNegativeRoots(c)`, `SignChanges(c)`,
`HasMultipleRoot(c)`, `RootBound(c)`, `CountRealRootsRational(num, den)`, `CountRealRootsIn(c, aNum, aDen, bNum, bDen)`,
`CountRealRootsInRational(num, den, aNum, aDen, bNum, bDen)`, `IsolateRealRoots(c)`, `RefineRealRoots(c, intervals, tolerance)`
and `RealRoots(c)`. The counts return `int`. `IsolateRealRoots` returns `(double Lo, double Hi)[]`; an interval is `(Lo, Hi]`.
`RefineRealRoots` and `RealRoots` return `RefinedRoot[]` (`Root`, `Width`).

**It fails when:** the input is not valid (an empty array, a degree above 30, a zero polynomial): `ErrorKind.InvalidInput`.
When the exact arithmetic overflows, the error is `ErrorKind.Overflow` (status 8); a count is never wrong.

```csharp
Console.WriteLine(Roots.CountRealRoots([1, -3, 0, 1]));
Console.WriteLine(Roots.RealRoots([1, -3, 0, 1])[0].Root);
```

Output (the test checks the count 3 and the root within 1e-9):

```text
3
-1.8793852415718166
```

Not in C#: rm_roots_sturm_sequence, rm_roots_square_free_part. The C library does not export them: their results are 128-bit integers.

### Detail functions

The C `_detail` functions fill the error detail. The methods above call them, so every failure
carries the fields of the C error detail. No separate method is needed.

### SolveSystem

`Roots.SolveSystem(f, x0, options)` finds `x` with `F(x) = 0` for `n` equations in `n` unknowns (1 to 50). The function `f(x, output)` reads `x`, writes the `n` residuals to `output` and returns `true`. It returns `false` to refuse a point. The result `SystemRoot` has `X`, `F`, `Stop`, `Residual`, `Condition`, `Iterations`, `Evaluations` and `JacobianEvaluations`. `Roots.SolveSystemWithJacobian(f, jac, x0, options)` also takes `jac`, which writes the `n * n` slopes by row. The overloads with `float` use f32. `Roots.SystemOptionsDefault()` gives the default `SystemOptions`. A refused point, a bad `n` or a bad option throws `RootsException` with kind `InvalidInput`. An exception in your function is kept and thrown again after the C call returns.

```csharp
var r = Roots.SolveSystem(
    (x, o) => { o[0] = x[0] * x[0] + x[1] * x[1] - 4; o[1] = x[0] * x[1] - 1; return true; },
    [2.0, 0.5]);
Console.WriteLine($"{r.X[0]:F6} {r.X[1]:F6}");
```

## C header coverage

Every function of the C header has a C# method (the real root count and isolation functions too). A test reads the header and checks this.
The `_f32` functions are the `float` overloads. `rm_roots_options_default_f32` is `OptionsDefaultF32`.
The header has no slice argument, so no method takes a span.

Not in this language: attach_derivative

The C header has no `attach_derivative` function.

## Release notes

- 0.1.2: C# binding for eight solvers, bracket expansion, default options, error details,
  status names and the native version. Both float precisions are supported.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
