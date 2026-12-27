# ricemath_roots, for Ada

**Languages:** [Rust](https://github.com/ricemath/ricemath-roots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-roots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-roots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-roots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-roots/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-roots/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-roots/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-roots/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-roots/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-roots/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-roots/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-roots/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-roots/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-roots/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-roots/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-roots/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-roots/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-roots/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-roots/blob/main/blood/README.md)

Many problems ask this question: for which input does a calculation give zero? This library answers it. The answer is called a root. For example, you know the balance of a loan after 12 months, and you want the interest rate that makes the balance zero. You write the calculation as a function. You give the library an interval where the answer must be. It returns the number that you want. Engineers, scientists and programmers use it.

In Ada, the library is the package `Ricemath_Roots` and its generic child `Ricemath_Roots.Generic_Roots`. It is written in Ada. It has no dependency on another Ada library. The library is in the repository. It is not in a package registry. You build it from a checkout.

## Install

- **Compiler:** GNAT with Ada 2022 support, and `gprbuild`. Only the tests need AUnit.
- **Platforms:** the GNAT targets with IEEE floating point. On these targets, `Long_Float` is a 64-bit number and `Float` is a 32-bit number. The tests run on Linux.
- **Alire, from a copy of this repository:** the crate is not in the Alire index yet. Make a copy of this repository. Then run `alr with ricemath_roots --use=<path of the copy>/ada` in your crate.
- **GPR:** put the folder `ada/` on `GPR_PROJECT_PATH`, and add `with "ricemath_roots.gpr";` to your project.
- **Import line, in your code:** `with Ricemath_Roots.Long_Float_Roots;` (or `Ricemath_Roots.Float_Roots` for single precision).
- **Check the build:** from the repository root, run `gprbuild -P ada/examples/examples.gpr -p -j2`. Then run `ada/build/examples/example`.

## Quick start

The first program finds the root of a function with `Bisect`, `Brent` and `Newton`, and widens an interval with `Expand_Bracket`. Here is the part that gets a result. It finds a root with `Brent` in the interval from 0 to 2:

```ada
declare
   Result : constant R.Root_Outcome := Brent (0.0, 2.0);
begin
   Show ("brent", Result);
end;
```

The second part shows an error. The interval from -1 to 1 has no sign change:

```ada
declare
   Result : constant R.Root_Outcome := Reject (-1.0, 1.0);
begin
   Put_Line ("error " & Status_Kind'Image (Result.Status));
   if Result.Status = No_Sign_Change then
      Put_Line (Images.Image (Result.Error));
   end if;
end;
```

The complete program is [ada/examples/example.adb](https://github.com/ricemath/ricemath-roots/blob/main/ada/examples/example.adb). This is its printed output:

<!-- expected output of ada/examples/example.adb -->
```text
bisect root 1.41421356237
stop TOLERANCE
iterations 40 evaluations 42
brent root 1.41421356237
stop TOLERANCE
iterations 16 evaluations 18
newton root 1.41421356237
stop TOLERANCE
iterations 36 evaluations 38
expanded [-0.25000000000, 1.75000000000] evaluations 6
error NO_SIGN_CHANGE
no sign change in the bracket [-1, 1]: f(lo) = 2, f(hi) = 2
callback calls 104
```

## Functions

`Ricemath_Roots.Generic_Roots` is generic over `type Real is digits <>`. The supplied instances are `Ricemath_Roots.Long_Float_Roots` (for `Long_Float`) and `Ricemath_Roots.Float_Roots` (for `Float`). The text below uses the short names `Long_Float_Roots` and `Float_Roots`. Single precision has the same functions as double precision, in `Float_Roots`.

Each solver is generic over your function. To use local state, declare a nested function and instantiate the solver in the same scope. For example, `function Brent is new R.Brent (F);` binds `F` without an access value or a global variable.

| Function | What it does | Call |
|---|---|---|
| [`Bisect`](#bisect) | Cuts the interval in half again and again | `Bisect (A, B, O)` |
| [`Brent`](#brent) | Fast and safe first choice | `Brent (A, B, O)` |
| [`TOMS748`](#toms748) | Few calls of your function | `TOMS748 (A, B, O)` |
| [`Chandrupatla`](#chandrupatla) | Quick on smooth functions, safe on hard ones | `Chandrupatla (A, B, O)` |
| [`ITP`](#itp) | Firm limit on the number of steps | `ITP (A, B, O)` |
| [`Ridders`](#ridders) | Smooth, steady search | `Ridders (A, B, O)` |
| [`Newton`](#newton) | Uses the slope | `Newton (A, B, X0, O)` |
| [`Halley`](#halley) | Uses the slope and the slope of the slope | `Halley (A, B, X0, O)` |
| [`Expand_Bracket`](#expand_bracket) | Looks for an interval with a sign change | `Expand_Bracket (A, B, Factor, Max_Steps)` |
| [`Quadratic_Roots`](#quadratic_roots) | The two roots of a quadratic, real or complex | `Quadratic_Roots (A, B, C)` |
| [`Cubic_Roots`](#cubic_roots) | The three roots of a cubic, real or complex | `Cubic_Roots (A, B, C, D)` |
| [`Polynomial_Roots`](#polynomial_roots) | All roots of a polynomial of any degree | `Polynomial_Roots (C, Z, Work, O, R)` |
| [`Polynomial_Root_Errors`](#polynomial_root_errors) | A bound for the distance of each root to the true root | `Polynomial_Root_Errors (C, Z, E, R)` |
| [`Polynomial_Roots_Work_Len`](#polynomial_roots_work_len) | The length of the work array | `Polynomial_Roots_Work_Len (Degree)` |
| [`Default_Options`](#default_options) | The standard settings | `Default_Options` |
| [`Solve_System`](#solve_system) | Root of a system of n equations | `Solve (X0, O)` |
| [`Solve_System_With_Jacobian`](#solve_system_with_jacobian) | The same, with your Jacobian | `Solve (X0, O)` |

Not in this language: attach_derivative

The words U and V mean the unit of the input `x` and the unit of the output `f(x)`. The library does not check units.

The six bracketing solvers return a `Root_Outcome`. When `Status = Ok`, select `Root` to get a `Root_Info` with these fields:

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `Root` | `Real` | U | The root |
| `Value` | `Real` | V | The function value at the root |
| `Lo`, `Hi` | `Real` | U | The ends of the final interval |
| `Iterations` | `Interfaces.Unsigned_32` | count | The number of rounds of the search |
| `Evaluations` | `Interfaces.Unsigned_32` | count | The number of calls of your function |
| `Stop` | `Stop_Reason` | none | `Exact_Zero`, `Tolerance` or `No_Progress` (the two ends are next to each other in floating point) |

The settings are the record `Options`, with the fields `Xtol`, `Rtol` and `Max_Iter`. The defaults are `2e-12`, `4 * Real'Model_Epsilon` and `100`. Both tolerances are finite and at least 0. `Max_Iter` is at least 1. The search stops when `abs (Hi - Lo) <= Xtol + Rtol * abs (Root)`.

### `Bisect`

- **In plain words:** Finds a root by cutting the interval in half again and again. Use it when you want the simplest and most certain method. It is slow, but it always works on a valid bracket.

- **Call:** `function Bisect is new R.Bisect (F);` and then `Result : constant R.Root_Outcome := Bisect (A, B, O);`. `O` is optional and defaults to `Default_Options`. `F` is a function `F (X : Real) return Real`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `F` | generic formal function | U to V | Your function | Returns a finite value |
  | `A`, `B` | `Real` | U | The ends of the interval | Finite; any order |
  | `O` | `Options` | none | The settings | Optional |

- **Result:** A `Root_Outcome`. See the `Root_Info` table above.
- **Errors:** The call returns a record. It raises no exception for these failures. Check `Result.Status` first. `No_Sign_Change`: `F (A)` and `F (B)` have the same sign and neither is 0; give an interval with a sign change. `Non_Finite_Value`: `F` returned NaN or infinity; change the interval or the function. `Invalid_Input`: an end or a setting is not valid (`Reason` tells which); correct it. `Iteration_Limit`: the search used `Max_Iter` rounds; raise `Max_Iter` or the tolerance. An exception from your own function is not caught: it goes up to your code.
- **Example:** `Bisect (0.0, 2.0)` for `x**2 - 2.0` gives the root 1.41421356237 with 42 evaluations and the stop `TOLERANCE`, as the Quick start output shows.
- **Method:** Bisection: it halves the interval and keeps the half with the sign change.

### `Brent`

- **In plain words:** Finds a root in an interval quickly and safely. Use it as your first choice when you have a bracket and no derivative.

- **Call:** `function Brent is new R.Brent (F);` and then `Brent (A, B, O)`.
- **Inputs:** The same as `Bisect`.
- **Result:** A `Root_Outcome`.
- **Errors:** The same as `Bisect`.
- **Example:** `Brent (0.0, 2.0)` gives the root 1.41421356237 with 18 evaluations and the stop `TOLERANCE`, as the Quick start output shows.
- **Method:** Brent's method: it uses interpolation and falls back to halving when the interpolation is poor.

### `TOMS748`

- **In plain words:** Finds a root in an interval with few calls of your function. Use it when each call is slow or costly.

- **Call:** `function TOMS748 is new R.TOMS748 (F);` and then `TOMS748 (A, B, O)`.
- **Inputs:** The same as `Bisect`.
- **Result:** A `Root_Outcome`.
- **Errors:** The same as `Bisect`.
- **Example:** `TOMS748 (0.0, 2.0)` with the same function as the Quick start finds the same root. Run it to see the number of evaluations.
- **Method:** TOMS 748: it uses higher-order interpolation inside the bracket and keeps the bracket valid.

### `Chandrupatla`

- **In plain words:** Finds a root in an interval with a good mix of speed and safety. Use it when you want a method that is quick on smooth functions and still safe on hard ones.

- **Call:** `function Chandrupatla is new R.Chandrupatla (F);` and then `Chandrupatla (A, B, O)`.
- **Inputs:** The same as `Bisect`.
- **Result:** A `Root_Outcome`.
- **Errors:** The same as `Bisect`.
- **Example:** `Chandrupatla (0.0, 2.0)` with the same function as the Quick start finds the same root. Run it to see the number of evaluations.
- **Method:** Chandrupatla's method: it uses quadratic interpolation and falls back to halving.

### `ITP`

- **In plain words:** Finds a root in an interval and bounds the work that it needs. Use it when you want a fast method with a firm limit on the number of steps.

- **Call:** `function ITP is new R.ITP (F);` and then `ITP (A, B, O)`.
- **Inputs:** The same as `Bisect`.
- **Result:** A `Root_Outcome`.
- **Errors:** The same as `Bisect`.
- **Example:** `ITP (0.0, 2.0)` with the same function as the Quick start finds the same root. Run it to see the number of evaluations.
- **Method:** ITP (interpolate, truncate, project): it interpolates, then moves the guess toward the middle of the interval.

### `Ridders`

- **In plain words:** Finds a root in an interval with a smooth, steady search. Use it when the function is smooth and you want a simple method that is faster than halving.

- **Call:** `function Ridders is new R.Ridders (F);` and then `Ridders (A, B, O)`.
- **Inputs:** The same as `Bisect`.
- **Result:** A `Root_Outcome`.
- **Errors:** The same as `Bisect`.
- **Example:** `Ridders (0.0, 2.0)` with the same function as the Quick start finds the same root. Run it to see the number of evaluations.
- **Method:** Ridders' method: it uses exponential interpolation and keeps a bracket as a safeguard.

### `Newton`

- **In plain words:** Finds a root when you can also give the slope of the function. Use it when the slope is easy to write and you have a good first guess.

- **Call:** `function Newton is new R.Newton (F);` and then `Newton (A, B, X0, O)`. `F` is a procedure `F (X : Real; Value, D1 : out Real)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `F` | generic formal procedure | U to V | Gives `Value` and the slope `D1` | `Value` is finite; `D1` has unit V per U |
  | `A`, `B` | `Real` | U | The ends of the interval | Finite; `F` changes sign between them |
  | `X0` | `Real` | U | The first guess | Finite; inside the closed interval |
  | `O` | `Options` | none | The settings | Optional |

- **Result:** A `Root_Outcome`.
- **Errors:** The same as `Bisect`. `Invalid_Input` also occurs when `X0` is not finite or is outside the interval. A zero or infinite slope is not an error: the search takes a bisection step.
- **Example:** `Newton (0.0, 2.0, 1.0)` for `x**2 - 2.0` gives the root 1.41421356237 with 38 evaluations and the stop `TOLERANCE`, as the Quick start output shows.
- **Method:** Newton's method: it follows the tangent line, and it uses bisection when a step is refused.

### `Halley`

- **In plain words:** Finds a root when you can give the slope and the slope of the slope. Use it when both are easy to write and you want fewer steps.

- **Call:** `function Halley is new R.Halley (F);` and then `Halley (A, B, X0, O)`. `F` is a procedure `F (X : Real; Value, D1, D2 : out Real)`.
- **Inputs:** The same as `Newton`, with the second derivative `D2` (unit V per U squared).
- **Result:** A `Root_Outcome`.
- **Errors:** The same as `Newton`.
- **Example:** `Halley (0.0, 2.0, 1.0)` with `Value = x**2 - 2.0`, `D1 = 2.0 * x` and `D2 = 2.0` finds the same root. Run it to see the number of evaluations.
- **Method:** Halley's method: it uses the first and second derivatives for each step, and it uses bisection when a step is refused.

### `Expand_Bracket`

- **In plain words:** Looks for an interval with a sign change when you only know a place to start. It makes the interval wider again and again, around the same centre. Use it before `brent` or `bisect`.

- **Call:** `Expand_Bracket (A, B, Factor, Max_Steps)`. The result is a `Bracket_Outcome`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `F` | generic formal function | U to V | Your function | Returns a finite value |
  | `A`, `B` | `Real` | U | The start interval | Finite; any order |
  | `Factor` | `Real` | none | How much the width grows at each step | Finite; greater than 1 |
  | `Max_Steps` | `Interfaces.Unsigned_32` | count | The largest number of widening steps | At least 0 |

- **Result:** When `Status = Ok`, select `Bracket`: a `Bracket_Info` with `Lo`, `Hi` (unit U), `F_Lo`, `F_Hi` (unit V) and `Evaluations`.
- **Errors:** A record, as for `Bisect`. `Invalid_Input`: `Factor` is not finite or not greater than 1, or an end is not finite or overflows. `Non_Finite_Value`: `F` returned NaN or infinity. `No_Sign_Change`: no zero and no sign change appeared within `Max_Steps`; use a larger `Factor` or `Max_Steps`.
- **Example:** The Quick start program widens an interval and prints `expanded [-0.25000000000, 1.75000000000] evaluations 6`.
- **Method:** Widening about a fixed centre: each step multiplies the width by `Factor`.

### `Quadratic_Roots`

- **In plain words:** Gives the two roots of `A x^2 + B x + C`, with no loss of digits by cancellation. It is in the package `Ricemath_Roots.Generic_Polynomial`. The instances are `Long_Float_Polynomial` and `Float_Polynomial`.
- **Call:** `R : constant Outcome := Quadratic_Roots (1.0, -3.0, 2.0);`
- **Inputs:** `A`, `B`, `C` (type `Real`, unit of the equation). `A` is the leading coefficient. All are finite and `A` is not 0.
- **Result:** An `Outcome`. When `Status = Ok`, select `Small`: a `Small_Roots` with `Count` (2) and the arrays `Re` and `Im` (indexes 0 to 2; unit U). Real roots come in ascending order. A complex pair has the positive imaginary part first.
- **Errors:** `Invalid_Input` when an input is not finite or `A` is 0. Exceptions are not used.
- **Example:** `Quadratic_Roots (1.0, -3.0, 2.0)` has the roots 1 and 2.
- **Method:** The stable quadratic formula.

### `Cubic_Roots`

- **In plain words:** Gives the three roots of `A x^3 + B x^2 + C x + D`.
- **Call:** `R : constant Outcome := Cubic_Roots (1.0, 0.0, 0.0, -1.0);`
- **Inputs:** `A`, `B`, `C`, `D` (type `Real`). `A` is the leading coefficient and is not 0. All are finite.
- **Result:** As for `Quadratic_Roots`, with `Count` = 3. The real root is first.
- **Errors:** `Invalid_Input`, or an error of `Brent` (for example `Iteration_Limit`).
- **Example:** `Cubic_Roots (1.0, 0.0, 0.0, -1.0)` has the real root 1 and a complex pair.
- **Method:** A real root by `Brent`, then the quadratic that is left.

### `Polynomial_Roots`

- **In plain words:** Finds all roots of a polynomial of any degree, real or complex. Use it when the degree is above 3.
- **Call:** `P.Polynomial_Roots (C, Z, Work, Result => R);` and with your options `P.Polynomial_Roots (C, Z, Work, O, R);`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `Coefficients` | `Real_Array` | none | The coefficients, constant term first (ascending powers) | At least 2 values, all finite, the last one not 0 |
  | `Roots` | `Complex_Array` (`in out`) | U | Receives the roots (`Re`, `Im`) | Exactly `Coefficients'Length - 1` elements |
  | `Work` | `Real_Array` (`in out`) | none | Work memory | At least `Polynomial_Roots_Work_Len (Degree)` elements |
  | `O` | `Options` | none | Only `Max_Iter` is read | Valid options |

- **Result:** `Result` is an `Outcome`. When `Status = Ok`, `Sweeps` is the number of sweeps and `Roots` holds the roots. Roots at 0 come last.
- **Errors:** `Invalid_Input` (a wrong length, a value that is not finite, a leading coefficient of 0, bad options) and `Iteration_Limit` (a root did not stop within `Max_Iter` sweeps). Exceptions are not used.
- **Example:** The roots of `x^2 + 2x + 5`, constant term first:

```ada
P.Polynomial_Roots (C, Z, Work, Result => R);
```

  `C` is `[5.0, 2.0, 1.0]`. The real and imaginary parts of the two roots are printed by the test that checks this page:

```text
-1.000000 2.000000
-1.000000 -2.000000
```

- **Method:** Aberth-Ehrlich iteration with start values from the Newton polygon.

### `Polynomial_Root_Errors`

- **In plain words:** Gives, for each root, a bound for the distance to the nearest true root. Use it after `Polynomial_Roots`.
- **Call:** `P.Polynomial_Root_Errors (C, Z, E, R);`
- **Inputs:** `Coefficients` as above, `Roots` (the output of `Polynomial_Roots`), `Errors` (`out`, one value per root).
- **Result:** `Errors (I)` is a bound in the unit U for root I.
- **Errors:** `Invalid_Input` for a wrong length or bad coefficients.
- **Example:** Call it with the `C` and `Z` of the example above.
- **Method:** The bound `n |p / p'|` at each root.

### `Polynomial_Roots_Work_Len`

- **In plain words:** Tells you how long the `Work` array must be.
- **Call:** `Polynomial_Roots_Work_Len (Degree)`
- **Inputs:** `Degree` (at least 1).
- **Result:** `3 * (Degree + 1)`.
- **Errors:** None.
- **Example:** `Polynomial_Roots_Work_Len (2)` is 9.
- **Method:** It returns a fixed formula.

### `Ricemath_Roots.Sturm` (real roots of an integer polynomial)

- **In plain words:** Counts the distinct real roots of a polynomial with whole-number coefficients, exactly, and finds them. It is a native port of the Rust module `sturm`: all 14 functions are there (`Square_Free_Part`, `Has_Multiple_Root`, `Sturm_Sequence`, `Count_Real_Roots`, `Count_Real_Roots_Rational`, `Count_Real_Roots_In`, `Count_Real_Roots_In_Rational`, `Count_Positive_Roots`, `Count_Negative_Roots`, `Sign_Changes`, `Root_Bound`, `Isolate_Real_Roots`, `Refine_Real_Roots`, `Real_Roots`). The package has no generic part: the coefficients are `Long_Long_Integer`, the roots are `Long_Float`.
- **Call:** `Count_Real_Roots (C, Result);` and `Real_Roots (C, Roots, Result);`
- **Inputs:** `C` is a `Coefficients` array, constant term first, 1 to 31 entries, the last one not 0. Intervals use `A_Num / A_Den` and `B_Num / B_Den` (the denominators are not 0 and `a` is below `b`). The unit of a root is the unit of `x`.
- **Result:** An `Outcome` record. `Count` holds a count, a degree or the number of items written; `Flag` and `Value` hold the answer of `Has_Multiple_Root` and `Root_Bound`. Roots are `Refined_Root` records (`Root`, `Width`); intervals are `Interval` records (`Lo`, `Hi`) of the form `(Lo, Hi]`. Integers of 128 bits are `Int128`.
- **Errors:** `Status = Invalid_Input` with a `Reason` (empty or zero polynomial, degree above 30, zero denominator, `a >= b`, output too short, bad tolerance). `Status = Overflow` when the exact 128-bit arithmetic does not fit: never a wrong count. No callback is used, so no exception crosses a call.
- **Example:** `Count_Real_Roots ((1, -3, 0, 1), R)` gives `R.Count = 3`; `Real_Roots ((6, -5, 1), Roots, R)` gives the roots 2 and 3. `ada/tests/src/test_sturm.adb` runs both and replays the common reference rows.
- **Method:** Sturm's theorem with exact pseudo-remainders; Brent's method for the refinement.

### `Default_Options`

- **In plain words:** Gives you the standard settings. Use it when you have no special need. You can change one field after that.
- **Call:** `O : Options := Default_Options;`
- **Inputs:** None.
- **Result:** An `Options` value with `Xtol` = 2e-12 (unit U), `Rtol` = `4 * Real'Model_Epsilon` (no unit) and `Max_Iter` = 100.
- **Errors:** None.
- **Example:** `O.Max_Iter := 200;` and then `Brent (0.0, 2.0, O)`.
- **Method:** It returns fixed values.

### `Solve_System`

- **In plain words:** Finds the point where n equations are all zero at the same time. Use it when you have a few unknowns and no formula for the slopes. It is in the package `Ricemath_Roots.Generic_Systems`. The instances are `Long_Float_Systems` and `Float_Systems`.

- **Call:** `function Solve is new S.Solve_System (F);` and then `Solve (X0, O)`. `F` is a procedure `F (X : Vector; Fx : out Vector; Allowed : out Boolean)`. `O` is a `System_Options` and defaults to `Default_Options`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `F` | generic formal procedure | unknowns in, equations out | Fills the n residuals `Fx`. It sets `Allowed` to false for a point that is not allowed | The residuals at the start point are finite |
  | `X0` | `Vector` | unknowns | The start point | 1 to 50 finite values (`Max_Unknowns`) |
  | `O` | `System_Options` | `F_Tol`: equations; `X_Tol`: unknowns | `F_Tol`, `X_Tol`, `Max_Evals`, and `Scale` and `Step` when `Has_Scale` or `Has_Step` is true | `F_Tol` and `X_Tol` are finite and at least 0; `Max_Evals` at least 1; `Scale` and `Step` have n finite values above 0 |

- **Result:** A `System_Outcome`. When `Status = Ok`, select `Root`: a `System_Root` with `Stop` (`Residual`, `Step`, `No_Progress` or `Evaluation_Limit`), `Residual` (the largest absolute residual), `Condition` (the condition estimate of the Jacobian), `Iterations`, `Evaluations`, `Jacobian_Evaluations`, `N` and the arrays `X` and `F` (the first `N` entries are the root and the residuals there). `No_Progress` means that the point may be a local minimum and no root. `Work_Len (N)` gives `2 n^2 + 11 n`; the Ada code keeps its work memory on the stack, so you do not need it.
- **Errors:** `Invalid_Input` with a `Reason` of type `System_Reason` (`Text (Reason)` gives the words): the number of unknowns is not 1 to 50, the start point or an option is not valid, or `F` refuses the start point or a difference step. `Non_Finite_Value`: `F` returned NaN or infinity at the start point or in a difference step; the fields `X` and `Value` say where. Exceptions are not used.
- **Example:** The circle and the hyperbola, from the point (2, 0.5):

```ada
function Solve_Circle is new S.Solve_System (Circle);
R : constant S.System_Outcome :=
Solve_Circle ([2.0, 0.5]);
```

  The root is 1.93185165 and 0.51763809. The output of the test that checks this page is:

```text
x 1.93185165 y 0.51763809 stop RESIDUAL
```

- **Method:** Powell's dogleg method with Broyden updates and a forward difference Jacobian.

### `Solve_System_With_Jacobian`

- **In plain words:** The same as `Solve_System`, and you give the Jacobian. Use it when the Jacobian is easy to write: it needs fewer calls of `F`.
- **Call:** `function Solve is new S.Solve_System_With_Jacobian (F, Jac);` and then `Solve (X0, O)`. `Jac` is a procedure `Jac (X : Vector; Jx : out Vector; Allowed : out Boolean)` that fills the row-major n by n Jacobian: `Jx ((I - 1) * N + J)` is the derivative of equation I by unknown J.
- **Inputs:** The same as `Solve_System`. `O.Step` is not used.
- **Result:** The same as `Solve_System`. The calls of `Jac` are in `Jacobian_Evaluations`.
- **Errors:** The same as `Solve_System`. `Invalid_Input` with `Jacobian_Refused` or `Jacobian_Not_Finite` when `Jac` refuses a point or gives a value that is not finite.
- **Example:** `Solve_Circle_Jac ([2.0, 0.5])` finds the same root with fewer calls of `F`.
- **Method:** The method of `Solve_System` with your Jacobian.

## Errors

`Root_Outcome` and `Bracket_Outcome` are records with a `Status_Kind` discriminant `Status`. Check `Status = Ok` before you select `Root` or `Bracket`. Otherwise select `Error`. To select the wrong variant raises `Constraint_Error`.

`Error_Info` has these fields:

| `Error_Status` | Fields | Cause |
|---|---|---|
| `No_Sign_Change` | `Lo`, `Hi`, `F_Lo`, `F_Hi` | The function has the same sign at both ends |
| `Non_Finite_Value` | `X`, `Value` | Your function returned NaN or infinity |
| `Invalid_Input` | `Reason` | An input or a setting is not valid. `Ricemath_Roots.Text` gives the text of the reason |
| `Iteration_Limit` | `Best`, `Last_Lo`, `Last_Hi`, `Iterations`, `Evaluations` | The search used `Max_Iter` rounds. The data is a partial estimate |

To print an error, instantiate the child `R.Images` (with a context clause for `Ricemath_Roots.Generic_Roots.Images`) and call `Images.Image (Result.Error)`. It gives the same text as the Rust library. Failures return records. An exception from your own function goes up to your code. Newton and Halley reject a start that is not finite or is outside the interval. Expansion rejects a factor that is not finite and greater than one.

## Number types

- `Real` is any floating-point type: `type Real is digits <>`.
- `Long_Float_Roots` uses `Long_Float`, and `Float_Roots` uses `Float`. On IEEE targets with GNAT, they have the same results as the Rust types `f64` and `f32`.
- Counts use `Interfaces.Unsigned_32`.
- Your function is your own. Its math library and the order of its operations can change the last bits of the root. Equal bits need equal number types and equal function results.
- The function must be continuous in the interval and have no pole. The caller must check this.
- `Sqrt`, `Ceiling`, `Floor` and `Copy_Sign` are exact or correctly rounded on supported GNAT IEEE targets, as in Rust.

## Accuracy

The project compared the results of both instances with the results of the Rust core on a large set of test problems. It also compared them with independent routes and with properties of the bracket. The compared values are the root bits, the counts, the stop reason and the error. They agree exactly. This is a test of many problems. It is not a guarantee for all inputs. For the accuracy of the methods themselves, see the validation report in the repository.

## Release notes

Newest first. This list holds only what an Ada user can see. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-roots/blob/main/CHANGELOG.md).

- **Unreleased:** an optional thin C binding (`Ricemath_Roots_C`) gives the Rust solvers to Ada. The Rust C library has functions that give the details of an error.
- **0.1.0 (Rust crate, 2026-12-08):** the first release of the core. The native Ada port gives the same solvers: bisection, Brent, TOMS 748, Chandrupatla, ITP, Ridders, Newton, Halley and bracket expansion. The Ada library is in this repository only, in no package registry.

## Help

Ask a question or report a problem on [the issues page](https://github.com/ricemath/ricemath-roots/issues).

## Technical notes

These notes are for maintainers.

### Status

| Part | Content | State |
|---|---|---|
| 1 | Alire crate, options and shared types | done |
| 2 | Floating operations | done |
| 3 | Fixture reader and AUnit replay | done |
| 4 | Bisect and error images | done |
| 5 | Brent and libm logarithms | done |
| 6 | Ridders and Chandrupatla | done |
| 7 | ITP and TOMS748 | done |
| 8 | Newton, Halley and Expand_Bracket | done |
| 9 | Document, checked example and README entry | done |
| 10 | Thin C binding | done |

### Names

| Rust | Ada |
|---|---|
| `Float` | Generic formal `type Real is digits <>` |
| `Options`, `Options::default()` | `Options`, `Default_Options` |
| `Root`, `Bracket` | `Root_Info`, `Bracket_Info` |
| `Result<Root, Error>`, `Result<Bracket, Error>` | `Root_Outcome`, `Bracket_Outcome` |
| `Stop` | `Stop_Reason` |
| `Error` | `Error_Info`, discriminated by `Error_Status` |

### Contracts and SPARK

The `Post` of each of `Bisect`, `Brent`, `Ridders`, `Chandrupatla`, `ITP`, `TOMS748`, `Newton` and `Halley` states that success has `Lo <= Root <= Hi` and `Iterations <= O.Max_Iter`. The `Post` of `Expand_Bracket` requires an endpoint zero or opposite signs and at most `2 + 2 * Max_Steps` evaluations, using wide arithmetic. `-gnata` enables assertions.

There are no `Pre` aspects: operations check input ranges internally so invalid tolerances, bracket ends, factors and starts retain their error results. `Error_Status` excludes `Ok`; discriminants protect variant access.

`Ricemath_Roots`, the enumeration and reason-text unit, is `SPARK_Mode => On`; the gate proves it with `gnatprove --level=2 --mode=silver`. `Generic_Roots` and its solver subunits, `Generic_Roots.Float_Ops`, `Generic_Roots.Images`, `Libm_Log2` and the supplied instances are `SPARK_Mode => Off`: SPARK models floats without NaN and infinities, which the API handles as Rust does. Tests and the example are Off for I/O, stateful callbacks and AUnit access values. Runtime contracts and fixture replay check the solvers.

`-gnatVa` enables validity checks; `-gnatVF` excludes float validity checks so NaN and infinities reach explicit API checks and return error records.

### Bits

`Log2` and `Log2f` in `Ricemath_Roots.Libm_Log2` are ported from libm 0.2.16. `-ffp-contract=off` prevents fused products and sums, preserving separate rounding. Tests check both supplied instances.

### Lint and tests

The Ada steps of `tools/gate.sh` run `gprbuild -P ada/ricemath_roots.gpr -p -j2` with `-gnat2022`, `-gnatwa`, `-gnatwe`, `-gnatVa`, `-gnatVF`, `-gnata`, `-gnaty3abcefhiklmnoOprsStux`, `-ffp-contract=off`, `-O1`; `gnatformat --check`; `gnatcheck` with `ada/gnatcheck.rules`; and `gnatprove --level=2 --mode=silver` with checks and warnings treated as errors.

AUnit tests build with `ada/tests/ricemath_roots_tests.gpr` and run from `ada/`. They replay `tests/fixtures/problems.tsv` and `tests/fixtures/problems_f32.tsv` against independent oracle and SciPy routes and bracket properties, and check errors, contracts and the Quick start example. The document test compares the two Ada blocks with `ada/examples/example.adb` and the printed output with a real run. The gate uses `-XRICEMATH_ROOTS_BUILD_ROOT=<absolute path to target/ada>` for outputs under `target/ada`.

Justified lint exceptions use `pragma Warnings (Off, "<text>", Reason => "<why>")` or `pragma Annotate (GNATcheck, Exempt_On, "<rule>", "<why>")` paired with `pragma Annotate (GNATcheck, Exempt_Off, "<rule>")`.

### Thin C binding

`ada/binding/ricemath_roots_c.gpr` supplies the optional C binding. Build the Rust static library first from the repository root:

```sh
cargo build --release -p ricemath-roots-capi
```

Add `with "ricemath_roots_c.gpr";` to your project and put `ada/binding/` on `GPR_PROJECT_PATH`. The project links `target/release/libricemath_roots_capi.a` by default; set `RICEMATH_ROOTS_CAPI_LIB` to an absolute library path to override it. It also links `dl`, `pthread` and `m` on Linux.

`Ricemath_Roots_C` mirrors every C header declaration. For the native Ada call shape, instantiate a solver in `Ricemath_Roots_C.Solvers.Long_Float_Roots` or `Ricemath_Roots_C.Solvers.Float_Roots`, using the options and outcomes from the corresponding native Ada package. Errors retain the C detail fields; callback exceptions are saved inside the trampoline and reraised after C returns.

Choose the binding to use the Rust implementation and obtain the Rust bits for the same callback values. Every function evaluation crosses from C to Ada. Choose the native Ada port for an Ada-only build and direct Ada callbacks. The binding requires the Rust C library and its standard-library runtime.

The AUnit agreement test in `ada/binding/tests/binding_tests.adb` compares both precisions against the native port on the generated fixtures, including all nine operations (derivative solvers use rows with derivatives). It checks the route O agreement bound and equal stop reasons, detailed error fields, nested callback contexts, and saved callback exceptions. Build it with `gprbuild -P ada/binding/tests/binding_tests.gpr -p -j2` and run the resulting `binding_tests` executable from `ada/`. It reports equal root-bit counts for each fixture file; the current counts are 1,742 for f64 and 1,645 for f32.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
