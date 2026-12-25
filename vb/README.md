# Visual Basic roots

**Languages:** [Rust](https://github.com/ricemath/ricemath-roots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-roots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-roots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-roots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-roots/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-roots/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-roots/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-roots/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-roots/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-roots/blob/main/kotlin/README.md) | [Fortran (under construction)](https://github.com/ricemath/ricemath-roots/blob/main/docs/pages/under-construction.md#fortran) | [COBOL](https://github.com/ricemath/ricemath-roots/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-roots/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-roots/blob/main/csharp/README.md) | [Excel (under construction)](https://github.com/ricemath/ricemath-roots/blob/main/docs/pages/under-construction.md#excel) | [PHP](https://github.com/ricemath/ricemath-roots/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-roots/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-roots/blob/main/vb/README.md)

Find where a function gives zero. Supply your function and an interval with a sign change.
The library returns a root, the function value, an interval and evaluation counts.
Visual Basic has two ways to use it. Visual Basic for .NET (VB.NET) uses the C# package
`RiceMath.Roots`. VBA (Excel, Access and Word, 64-bit) calls the C library through one module file.
The source folder is [vb/](https://github.com/ricemath/ricemath-roots/tree/main/vb).

## Install

### VB.NET

Build the C library first, from a checkout of the repository:

```sh
cargo build --release -p ricemath-roots-capi
```

Then add a project reference to `csharp/src/RiceMath.Roots.csproj` of the checkout to your VB.NET
project file:

```xml
<ItemGroup>
  <ProjectReference Include="/path/to/ricemath-roots/csharp/src/RiceMath.Roots.csproj" />
</ItemGroup>
```

Set `RICEMATH_ROOTS_LIB` to the built C library, for example `target/release/libricemath_roots_capi.so`
in the checkout. It needs .NET 10 or newer. VB.NET calls the methods of the C# package as they are;
there is no second wrapper. The page of the
[C# package](https://github.com/ricemath/ricemath-roots/blob/main/csharp/README.md) tells more
about the loader and `RICEMATH_ROOTS_LIB`.

A package in the NuGet registry comes with a later release; until then use the project reference.

### VBA

1. Get `ricemath_roots_capi.dll`, built for 64-bit Windows, and put it next to the Office program,
   or in a folder of the `PATH`.
2. In the VBA editor, choose File, Import File, and pick `vb/vba/RiceMathRoots.bas`.

The module uses `Declare PtrSafe` and `LongPtr`, so it needs 64-bit Office (VBA 7). It does not work
in 32-bit Office or in VBA 6.

**VBA does not run in the gate.** No Office program is in the test setup. The gate makes the
`Declare` lines from the C header with `tools/vb/gen_vba.py` and compares them with the file. That
checks the names, the types and the argument passing (`ByVal` for numbers and pointers, `ByRef`
for structures) against the header. It does not run a VBA call. Test the module in your own Office
before you rely on it.

## Complete example

Save this program as `Program.vb` in a project that references `RiceMath.Roots`:

```vb
Imports System
Imports System.Globalization
Imports RiceMath.Roots

Module Example
    Sub Main()
        Dim result = Roots.Brent(Function(x As Double) x * x - 2.0, 0.0, 2.0)
        Console.WriteLine("root = " & result.Root.ToString("F10", CultureInfo.InvariantCulture))
        Try
            Roots.Brent(Function(x As Double) x * x + 1.0, -1.0, 1.0)
        Catch ex As RootsException
            Console.WriteLine(ex.Kind.ToString())
            Console.WriteLine(ex.Lo.ToString(CultureInfo.InvariantCulture) & " " & ex.Hi.ToString(CultureInfo.InvariantCulture))
        End Try
        ' Two equations: x*x + y*y = 4 and x*y = 1. VB cannot index a Span, so the function reads and writes arrays.
        Dim f As SystemFunction = Function(x, o)
                                      Dim v = x.ToArray()
                                      Call (New Double() {v(0) * v(0) + v(1) * v(1) - 4.0, v(0) * v(1) - 1.0}).AsSpan().CopyTo(o)
                                      Return True
                                  End Function
        Dim jac As SystemFunction = Function(x, o)
                                        Dim v = x.ToArray()
                                        Call (New Double() {2.0 * v(0), 2.0 * v(1), v(1), v(0)}).AsSpan().CopyTo(o)
                                        Return True
                                    End Function
        Dim plain = Roots.SolveSystem(f, {2.0, 0.5})
        Dim withJacobian = Roots.SolveSystemWithJacobian(f, jac, {2.0, 0.5})
        Console.WriteLine("x = " & plain.X(0).ToString("F6", CultureInfo.InvariantCulture) & ", y = " & plain.X(1).ToString("F6", CultureInfo.InvariantCulture))
        Console.WriteLine("x = " & withJacobian.X(0).ToString("F6", CultureInfo.InvariantCulture) & ", y = " & withJacobian.X(1).ToString("F6", CultureInfo.InvariantCulture))
    End Sub
End Module
```

Run it with the path of your C library:

```sh
RICEMATH_ROOTS_LIB=/path/libricemath_roots_capi.so dotnet run
```

Output:

```text
root = 1.4142135624
NoSignChange
-1 1
x = 1.931852, y = 0.517638
x = 1.931852, y = 0.517638
```

The gate builds this program, runs it and compares the output with the block above.

### VBA example

Put the callback and the call in standard modules. A callback must be a `Public Function` of a
standard module, with `ByVal x As Double, ByVal ctx As LongPtr`. A class method does not work.
A callback must not raise a VBA error: an error that leaves a callback crosses the C library and can
close the Office program.

```vb
Public Function Square2(ByVal x As Double, ByVal ctx As LongPtr) As Double
    Square2 = x * x - 2#
End Function

Public Sub Demo()
    Dim res As RmResult, detail As RmError
    If RootsBrent(AddressOf Square2, 0#, 2#, res, detail) = 0 Then
        Debug.Print "root = " & Format(res.root, "0.0000000000")
    Else
        Debug.Print RootsErrorText(detail)
    End If
End Sub
```

The VBA example is not run by the gate. In the Immediate window it prints `root = 1.4142135624`
with a point or a comma as your Windows setting says.

## Errors

In VB.NET every failed C operation raises `RootsException`. `Kind` is an `ErrorKind` value.
The properties `X`, `Value`, `Lo`, `Hi`, `FLo`, `FHi` and `Reason` are the C error detail.
Unused numeric fields are NaN. A status code of the C library never reaches you as a number.
An iteration limit gives the best estimate in `X` and the remaining interval in `Lo` and `Hi`.
The example above shows a `NoSignChange` error with its interval. The process does not stop.
An exception from your callback stops the solve and is raised again in your code.

In VBA no function raises an error. Each `Roots...` function returns the status: 0 is success.
The structure `detail` holds the fields (`status`, `x`, `value`, `lo`, `hi`, `f_lo`, `f_hi` and
`reason`). `RootsErrorText(detail)` gives the name of the kind, and the reason for invalid input.
`RootsStatusName(status)` gives the name of any status.

## Functions

Methods are shared members of `Roots` in VB.NET. Each solver has a `Double` overload and a `Single`
overload. Use `Options` for Double or `OptionsF32` for Single. A C structure result is a
`Structure` (`Result`, `ResultF32`, `Bracket`, `BracketF32`). Every solver takes `options` as an
optional last argument.

Unit U is the unit of input x. Unit V is the unit of your function value.
The library does not choose or convert units. Relative tolerances and counts have no unit.

Methods are shared members of `Roots`. Each solver has a `double` overload and a `float` overload.
Use `Options` for double or `OptionsF32` for float. A C struct result is a `readonly record struct`
(`Result`, `ResultF32`, `Bracket`, `BracketF32`). Every solver takes `options` as an optional last argument.

Unit U is the unit of input x. Unit V is the unit of your function value.
The library does not choose or convert units. Relative tolerances and counts have no unit.


### Bisect

**In plain words:** Finds a root by cutting the interval in half again and again. Use it when you want the simplest and most certain method. It is slow, but it always works on a valid bracket.

**Call:** `Roots.Bisect(f, a, b, options)`. It returns `Result` (`BracketF32` or `ResultF32` for float).

**Result:** The root (unit U) in `Root`, the function value there (unit V) in `Value`, the final interval in `Lo` and `Hi`, the count `Iterations`, the count `Evaluations` of calls of `f`, and the reason `Stop` that the search stopped.

**It fails when:** the interval has no sign change, an end or a value is not finite, an option is not valid, or the search uses all its iterations. It raises `RootsException`.

### Brent

**In plain words:** Finds a root in an interval quickly and safely. Use it as your first choice when you have a bracket and no derivative.

**Call:** `Roots.Brent(f, a, b, options)`. It returns `Result` (`BracketF32` or `ResultF32` for float).

**Result:** The root (unit U) in `Root`, the function value there (unit V) in `Value`, the final interval in `Lo` and `Hi`, the count `Iterations`, the count `Evaluations` of calls of `f`, and the reason `Stop` that the search stopped.

**It fails when:** the interval has no sign change, an end or a value is not finite, an option is not valid, or the search uses all its iterations. It raises `RootsException`.

### Toms748

**In plain words:** Finds a root in an interval with few calls of your function. Use it when each call is slow or costly.

**Call:** `Roots.Toms748(f, a, b, options)`. It returns `Result` (`BracketF32` or `ResultF32` for float).

**Result:** The root (unit U) in `Root`, the function value there (unit V) in `Value`, the final interval in `Lo` and `Hi`, the count `Iterations`, the count `Evaluations` of calls of `f`, and the reason `Stop` that the search stopped.

**It fails when:** the interval has no sign change, an end or a value is not finite, an option is not valid, or the search uses all its iterations. It raises `RootsException`.

### Chandrupatla

**In plain words:** Finds a root in an interval with a good mix of speed and safety. Use it when you want a method that is quick on smooth functions and still safe on hard ones.

**Call:** `Roots.Chandrupatla(f, a, b, options)`. It returns `Result` (`BracketF32` or `ResultF32` for float).

**Result:** The root (unit U) in `Root`, the function value there (unit V) in `Value`, the final interval in `Lo` and `Hi`, the count `Iterations`, the count `Evaluations` of calls of `f`, and the reason `Stop` that the search stopped.

**It fails when:** the interval has no sign change, an end or a value is not finite, an option is not valid, or the search uses all its iterations. It raises `RootsException`.

### Itp

**In plain words:** Finds a root in an interval and bounds the work that it needs. Use it when you want a fast method with a firm limit on the number of steps.

**Call:** `Roots.Itp(f, a, b, options)`. It returns `Result` (`BracketF32` or `ResultF32` for float).

**Result:** The root (unit U) in `Root`, the function value there (unit V) in `Value`, the final interval in `Lo` and `Hi`, the count `Iterations`, the count `Evaluations` of calls of `f`, and the reason `Stop` that the search stopped.

**It fails when:** the interval has no sign change, an end or a value is not finite, an option is not valid, or the search uses all its iterations. It raises `RootsException`.

### Ridders

**In plain words:** Finds a root in an interval with a smooth, steady search. Use it when the function is smooth and you want a simple method that is faster than halving.

**Call:** `Roots.Ridders(f, a, b, options)`. It returns `Result` (`BracketF32` or `ResultF32` for float).

**Result:** The root (unit U) in `Root`, the function value there (unit V) in `Value`, the final interval in `Lo` and `Hi`, the count `Iterations`, the count `Evaluations` of calls of `f`, and the reason `Stop` that the search stopped.

**It fails when:** the interval has no sign change, an end or a value is not finite, an option is not valid, or the search uses all its iterations. It raises `RootsException`.

### Newton

**In plain words:** Finds a root when you can also give the slope of the function. Use it when the slope is easy to write and you have a good first guess.

**Call:** `Roots.Newton(f, a, b, x0, options)`. It returns `Result` (`BracketF32` or `ResultF32` for float).

`f` returns the value and the first derivative as a tuple, `(value, d1)`.

**Result:** The root (unit U) in `Root`, the function value there (unit V) in `Value`, the final interval in `Lo` and `Hi`, the count `Iterations`, the count `Evaluations` of calls of `f`, and the reason `Stop` that the search stopped.

**It fails when:** the interval has no sign change, an end or a value is not finite, an option is not valid, or the search uses all its iterations. It raises `RootsException`.

### Halley

**In plain words:** Finds a root when you can give the slope and the slope of the slope. Use it when both are easy to write and you want fewer steps.

**Call:** `Roots.Halley(f, a, b, x0, options)`. It returns `Result` (`BracketF32` or `ResultF32` for float).

`f` returns the value, the first derivative and the second derivative as a tuple, `(value, d1, d2)`.

**Result:** The root (unit U) in `Root`, the function value there (unit V) in `Value`, the final interval in `Lo` and `Hi`, the count `Iterations`, the count `Evaluations` of calls of `f`, and the reason `Stop` that the search stopped.

**It fails when:** the interval has no sign change, an end or a value is not finite, an option is not valid, or the search uses all its iterations. It raises `RootsException`.

### ExpandBracket

**In plain words:** Looks for an interval with a sign change when you only know a place to start. It makes the interval wider again and again, around the same centre. Use it before `brent` or `bisect`.

**Call:** `Roots.ExpandBracket(f, a, b, factor, maxSteps)`. It returns `Bracket` (`BracketF32` or `ResultF32` for float).

**Result:** The interval `Lo` and `Hi` (unit U), the values `FLo` and `FHi` there (unit V) and the count `Evaluations`. `factor` grows the interval and `maxSteps` is the most growth steps.

**It fails when:** the interval has no sign change, an end or a value is not finite, an option is not valid, or the search uses all its iterations. It raises `RootsException`.

### OptionsDefault

`Roots.OptionsDefault()` and `Roots.OptionsDefaultF32()` take no input. They return the default `Options` or
`OptionsF32`: the absolute tolerance (unit U), the relative tolerance and the iteration count.
Create a new options value to choose other settings.

### Version

`Roots.Version()` takes no input and returns the version text of the C library.

### StatusName

`Roots.StatusName(ErrorKind kind)` returns the text name that the C library gives to an error kind.

### SystemWorkLen

`Roots.SystemWorkLen(n)` gives the work length of the C library for `n` unknowns (a `UInteger`): 2 n^2 + 11 n, or 0 for n outside 1 to 50.
The methods below make the work area for you. Unit U is the unit of each unknown and unit V is the unit of each residual.

### SystemOptionsDefault

`Roots.SystemOptionsDefault()` and `Roots.SystemOptionsDefaultF32()` take no input. They return the default `SystemOptions` or `SystemOptionsF32`:
`FTol` (unit V), `XTol` (unit U), `MaxEvals` (a count) and `Scale` and `Step`, which are `Nothing`.

### SolveSystem

**In plain words:** finds x with F(x) = 0 for n equations in n unknowns (n from 1 to 50). The Jacobian is found by differences.

**Inputs:** `f`: a `SystemFunction` delegate that reads `x` (unit U), writes the n residuals (unit V) to its second argument and returns `True`, or `False` to refuse the point.
`x0`: the start point, n values (unit U). `options`: a `SystemOptions` (default: `SystemOptionsDefault()`). `Single` overloads take `SystemFunctionF32`, `Single()` and `SystemOptionsF32`.

**Result:** a `SystemRoot`: `X` (the root, unit U), `F` (the residuals there, unit V), `Stop` (`Residual`, `Step`, `NoProgress` or `EvaluationLimit`), `Residual`, `Condition`, `Iterations`, `Evaluations` and `JacobianEvaluations`.

**It fails when:** the start point has no value or more than 50 values, an option is not valid, or `f` returns `False`. It raises `RootsException` with `Kind` `InvalidInput`.
An exception that `f` raises stops the solve and reaches you unchanged; the process goes on.

### SolveSystemWithJacobian

The same as `SolveSystem`, with a second `SystemFunction` `jac` that writes the n*n Jacobian row by row: output(i*n+j) is the derivative of equation i by unknown j. Inputs, result and errors are the same.

**VB.NET limit for system functions.** The delegates use `Span` types, which VB.NET cannot name or index. Write the function as a lambda assigned to a `SystemFunction`
variable, read x with `x.ToArray()` and write the result with `Call (New Double() {...}).AsSpan().CopyTo(o)`. The complete example above solves two equations
(x*x + y*y = 4 and x*y = 1) both ways, and the gate compares its output with the page.

### Detail functions

The C `_detail` functions fill the error detail. The methods above call them, so every failure
carries the fields of the C error detail. No separate method is needed.

## VBA functions

`RiceMathRoots.bas` has one `Declare PtrSafe` line for each of the 55 functions of the C header. The
small public functions are `RootsBisect`, `RootsBrent`, `RootsToms748`, `RootsChandrupatla`,
`RootsItp`, `RootsRidders`, `RootsNewton`, `RootsHalley`, `RootsExpandBracket`, `RootsOptionsDefault`,
`RootsVersion`, `RootsStatusName` and `RootsErrorText`. They use the default options and Double.
The `Single` functions (`_f32`) and the functions with your own options are declared but private:
copy a `Declare` line and make it `Public` to call them.

**VBA limits.** No function of the header is out of reach, but each solver needs a callback, and
these limits apply to all of them:

- A callback must be a `Public Function` of a standard module, passed with `AddressOf`. It cannot be
  a class method, a lambda or a closure. Keep the data of the callback in a module variable: the
  `ctx` pointer is only a number for you.
- The callbacks of `Newton` and `Halley` have no return value. They write the value and the
  derivatives to `ByRef` arguments.
- A callback must not raise a VBA error and must not call `End`.
- VBA cannot run `rm_roots_*` in 32-bit Office. The module is for 64-bit Office only.
- The `reason` of an error is a byte array, because a VBA `String` has two bytes for each character.

## C header coverage

Every function of the C header has a VB.NET method (through the C# package) and a `Declare` line in
the VBA module. A test reads the header and checks both. The `_f32` functions are the `Single`
overloads. `rm_roots_options_default_f32` is `OptionsDefaultF32`. `_detail` functions are called by
the methods, so no separate method is needed in VB.NET.

Not in this language: attach_derivative

The only functions that this page does not offer are those of the polynomial roots; [docs/language-coverage.md](../docs/language-coverage.md) lists each one.

The C header has no `attach_derivative` function.

## Release notes

- 0.2.0: first release of the Visual Basic page. VB.NET uses the C# package for the eight solvers,
  bracket expansion, default options, error details, status names and the native version. The
  VBA module `RiceMathRoots.bas` is a pilot for 64-bit Office and is not run in the gate.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
