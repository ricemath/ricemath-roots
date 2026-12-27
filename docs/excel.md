# Use ricemath-roots in Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-roots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-roots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-roots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-roots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-roots/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-roots/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-roots/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-roots/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-roots/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-roots/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-roots/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-roots/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-roots/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-roots/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-roots/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-roots/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-roots/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-roots/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-roots/blob/main/blood/README.md)

Many problems ask this question: for which input does a calculation give zero? This library answers it. The answer is called a root. In Excel, you type a worksheet formula in a cell, and the cell shows the root. The formulas are custom functions in the `ROOTS` namespace. They call the same Rust solvers as the other pages of this library.

## Install

Excel has two ways to add custom functions. This page uses the first way.

- **Office.js add-in:** a small web app that Excel loads. It works in Excel on Windows, Mac and the web. Excel needs a version that supports custom functions. The add-in runs the Rust code as a WebAssembly module.
- **XLL add-in:** a native file for Excel on Windows. It is not available yet.

Nothing is on AppSource and nothing is on npm yet. Build the add-in from the repository. You need Node 22 or later.

```sh
node excel/tools/addin.mjs build target/excel/dist
```

Serve `target/excel/dist` over HTTPS on `localhost:3000`. In Excel, choose Insert > Add-ins > Upload My Add-in, and pick the manifest. The URLs in the manifest are placeholders. Then type a formula such as `=ROOTS.BRENT(0, 2)` in a cell.

## Quick start

Type this formula in a worksheet cell. It finds the root of `x * x - 2` between 0 and 2. The exact root is the square root of 2.

```text
=ROOTS.BRENT(0, 2)
```

The cell shows `1.41421356237` (12 significant digits). To see how an error looks, give an interval with no sign change:

```text
=ROOTS.BRENT(2, 3)
```

The cell shows `#NUM!`. Hover over the cell to read `invalid input (no_sign_change)`. To catch the error in a sheet, write `=IFERROR(ROOTS.BRENT(2, 3), "no root here")`.

This script prints the cells that an Excel user sees: five values with 12 significant digits and two error cells. The last two lines are results that fill several cells: one row for each root, with the real part and then the imaginary part.

<!-- expected output of excel/examples/example.ts -->
```text
formula | cell
=ROOTS.BISECT(0, 2) | 1.41421356237
=ROOTS.BRENT(0, 2) | 1.41421356237
=ROOTS.TOMS748(0, 2) | 1.41421356237
=ROOTS.NEWTON(0, 2, 1) | 1.41421356237
=ROOTS.HALLEY(0, 2, 1) | 1.41421356237
=ROOTS.BRENT(2, 3) | #NUM! invalid input (no_sign_change)
=ROOTS.BISECT(0, 2, 1) | #VALUE! roots error (iteration_limit)
=ROOTS.QUADRATIC_ROOTS(1, -3, 2) | 1.000000 0.000000; 2.000000 0.000000
=ROOTS.POLYNOMIAL_ROOTS(A1:C1) | -1.000000 2.000000; -1.000000 -2.000000
```

## Functions

Every function uses double precision only (`f64`). Excel has no `f32` form. Units: U is the unit of `x`, and V is the unit of `f(x)`. The library assigns no physical units.

| Function | Excel formula | What it does |
|---|---|---|
| [`bisect`](#bisect) | `=ROOTS.BISECT(...)` | Finds a root by cutting the interval in half again and again. |
| [`brent`](#brent) | `=ROOTS.BRENT(...)` | Finds a root in an interval quickly and safely. |
| [`toms748`](#toms748) | `=ROOTS.TOMS748(...)` | Finds a root in an interval with few calls of your function. |
| [`chandrupatla`](#chandrupatla) | `=ROOTS.CHANDRUPATLA(...)` | Finds a root in an interval with a good mix of speed and safety. |
| [`itp`](#itp) | `=ROOTS.ITP(...)` | Finds a root in an interval and bounds the work that it needs. |
| [`ridders`](#ridders) | `=ROOTS.RIDDERS(...)` | Finds a root in an interval with a smooth, steady search. |
| [`newton`](#newton) | `=ROOTS.NEWTON(...)` | Finds a root when you can also give the slope of the function. |
| [`halley`](#halley) | `=ROOTS.HALLEY(...)` | Finds a root when you can give the slope and the slope of the slope. |
| [`QUADRATIC_ROOTS`](#all-roots-of-a-polynomial) | `=ROOTS.QUADRATIC_ROOTS(a, b, c)` | Finds both roots of a quadratic, real or complex. |
| [`CUBIC_ROOTS`](#all-roots-of-a-polynomial) | `=ROOTS.CUBIC_ROOTS(a, b, c, d)` | Finds the three roots of a cubic, real or complex. |
| [`POLYNOMIAL_ROOTS`](#all-roots-of-a-polynomial) | `=ROOTS.POLYNOMIAL_ROOTS(coefficients)` | Finds all roots of a polynomial of any degree. |
| [`POLYNOMIAL_ROOT_ERRORS`](#all-roots-of-a-polynomial) | `=ROOTS.POLYNOMIAL_ROOT_ERRORS(coefficients, roots)` | Gives a distance bound for each root. |
| [`POLYNOMIAL_ROOTS_WORK_LEN`](#all-roots-of-a-polynomial) | `=ROOTS.POLYNOMIAL_ROOTS_WORK_LEN(degree)` | Gives the length of the work memory. |

A cell cannot hold a callback. A function that needs your own code has no Excel form. The batch functions and the `Options` methods have no Excel form.

Not in this language: expand_bracket, attach_derivative

## All roots of a polynomial

These five functions take only numbers from cells, so they have an Excel form. They find the real and complex roots of a polynomial with real coefficients. A result with several roots fills one row for each root: the real part, then the imaginary part. Units: a root has the unit of `x`. The checked example is the last two lines of the output block in [Quick start](#quick-start).

- `=ROOTS.QUADRATIC_ROOTS(a, b, c)`: the roots of `a x^2 + b x + c`. `a` is the leading coefficient and is not 0. The result has two rows. Example: `=ROOTS.QUADRATIC_ROOTS(1, -3, 2)` shows `1 0` and `2 0`.
- `=ROOTS.CUBIC_ROOTS(a, b, c, d)`: the roots of `a x^3 + b x^2 + c x + d`. `a` is not 0. The result has three rows; the real root is first.
- `=ROOTS.POLYNOMIAL_ROOTS(coefficients)`: all roots. Give the coefficients in one row or one column, with the constant term first (ascending powers): 2 to 129 cells, all finite, the last one not 0. The result has one row for each root. Example: with `5`, `2` and `1` in `A1:C1`, `=ROOTS.POLYNOMIAL_ROOTS(A1:C1)` shows `-1 2` and `-1 -2`.
- `=ROOTS.POLYNOMIAL_ROOT_ERRORS(coefficients, roots)`: for each root, a bound for the distance to the nearest true root. `roots` is the block of two columns that `POLYNOMIAL_ROOTS` gave. The result has one row for each root.
- `=ROOTS.POLYNOMIAL_ROOTS_WORK_LEN(degree)`: `3 * (degree + 1)`. It is for information: the add-in manages its own memory.

Errors: an input that is not finite, `a = 0`, a wrong number of cells or a leading coefficient of 0 gives `#NUM!` (`invalid input (invalid_input)`). A root that does not stop gives `#VALUE!` (`roots error (iteration_limit)`). A cell cannot hold a callback, and these functions take none. `excel/tests/addin.test.ts` and the wasm test `wasm/tests/polynomial.mjs` replay the common reference rows of the Rust tests.

## Real roots of a polynomial with whole-number coefficients

These 12 functions count the real roots of a polynomial exactly and find them. The coefficients are a row (or a column) of whole numbers, constant term first. A whole number is safe up to 9 007 199 254 740 991; a cell with a fraction or a larger number gives `#NUM!`. At most 31 cells; the last one is not 0. Example: for `x^3 - 3x + 1`, put `1`, `-3`, `0` and `1` in `A1:D1`. Then `=ROOTS.COUNT_REAL_ROOTS(A1:D1)` shows `3`, and `=ROOTS.REAL_ROOTS(A1:D1)` fills three rows with a root and the width of its last bracket (0 when exact). A polynomial that has no real root gives `#N/A` in the functions that return rows.

- `=ROOTS.COUNT_REAL_ROOTS(coefficients)`: the number of distinct real roots. `COUNT_POSITIVE_ROOTS` and `COUNT_NEGATIVE_ROOTS` count the roots above and below 0.
- `=ROOTS.COUNT_REAL_ROOTS_IN(coefficients, a_num, a_den, b_num, b_den)`: the roots in `(a, b]` with `a = a_num / a_den` and `b = b_num / b_den`. `a` is below `b`; the denominators are not 0. Example: for `-2`, `0`, `1` in `A1:C1`, `=ROOTS.COUNT_REAL_ROOTS_IN(A1:C1, 0, 1, 2, 1)` shows `1`.
- `=ROOTS.COUNT_REAL_ROOTS_RATIONAL(numerators, denominators)` and `=ROOTS.COUNT_REAL_ROOTS_IN_RATIONAL(numerators, denominators, a_num, a_den, b_num, b_den)`: the same, with coefficient `i` equal to `numerators[i] / denominators[i]`. The denominators are not 0 and both blocks have the same number of cells.
- `=ROOTS.HAS_MULTIPLE_ROOT(coefficients)`: `TRUE` when a root is repeated. `=ROOTS.SIGN_CHANGES(coefficients)`: the sign changes of the coefficients (Descartes' rule). `=ROOTS.ROOT_BOUND(coefficients)`: a number `B` with every root of absolute value below `B`.
- `=ROOTS.ISOLATE_REAL_ROOTS(coefficients)`: one row `lo`, `hi` for each real root, rising. The interval is `(lo, hi]`; a root that is exactly at a dyadic end gives `lo = hi`.
- `=ROOTS.REFINE_REAL_ROOTS(coefficients, intervals, tolerance)`: one row `root`, `width` for each interval. `tolerance` is 0 or more, in the unit of `x`.
- `=ROOTS.REAL_ROOTS(coefficients)`: isolation and refinement in one call.

Errors: a cell that is not a safe whole number, a zero polynomial, a degree above 30, `a` not below `b` or a zero denominator gives `#NUM!`. When the exact 128-bit arithmetic does not fit, the result is `#VALUE!` (`roots error (overflow)`), never a wrong count. `sturm_sequence` and `square_free_part` have no Excel form: their results are 128-bit integers that a cell cannot hold. There is no `excel-xll/` folder. `excel/tests/sturm.test.ts` replays the common reference rows of the Rust tests.

### `solve_system` and `solve_system_with_jacobian`

Not in Excel. These two functions find the root of a system of n equations in n unknowns. Each one needs your own function that fills n residuals (and, for the second, a Jacobian function). A cell cannot hold such a function, and a function of the add-in gets only numbers from cells. So the add-in has no `=ROOTS.` form for them. Use the [JavaScript module](wasm.md): `solveSystem` and `solveSystemWithJacobian`, in `wasm/js`.

### `bisect`

**In plain words:** Finds a root by cutting the interval in half again and again. Use it when you want the simplest and most certain method. It is slow, but it always works on a valid bracket.

**Call:** `=ROOTS.BISECT(a, b)`. Type it in a cell. The cell shows the root. The function solves the built-in problem `x * x - 2`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number (cell or value) | U | One end of the interval | Finite |
| `b` | number (cell or value) | U | The other end of the interval | Finite; `f` must change sign between `a` and `b` |

**Result:** One number (unit U): the root. The cell shows 12 significant digits.

**Errors:**

| Cell error | Cause | How to fix it |
|---|---|---|
| `#NUM!` (`invalid input (no_sign_change)`) | The function has the same sign at both ends | Choose an interval where the sign changes |
| `#NUM!` (`invalid input (invalid_input)`) | An input is not finite | Give finite numbers |
| `#VALUE!` (`roots error (<code>)`) | The search stopped for another reason, for example `iteration_limit` | Choose a better interval |

**Example:**

```text
=ROOTS.BISECT(0, 2)
```

The cell shows `1.41421356237`.

**Method:** Bisection: it halves the interval and keeps the half with the sign change.

### `brent`

**In plain words:** Finds a root in an interval quickly and safely. Use it as your first choice when you have a bracket and no derivative.

**Call:** `=ROOTS.BRENT(a, b)`. Type it in a cell. The cell shows the root. The function solves the built-in problem `x * x - 2`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number (cell or value) | U | One end of the interval | Finite |
| `b` | number (cell or value) | U | The other end of the interval | Finite; `f` must change sign between `a` and `b` |

**Result:** One number (unit U): the root. The cell shows 12 significant digits.

**Errors:**

| Cell error | Cause | How to fix it |
|---|---|---|
| `#NUM!` (`invalid input (no_sign_change)`) | The function has the same sign at both ends | Choose an interval where the sign changes |
| `#NUM!` (`invalid input (invalid_input)`) | An input is not finite | Give finite numbers |
| `#VALUE!` (`roots error (<code>)`) | The search stopped for another reason, for example `iteration_limit` | Choose a better interval |

**Example:**

```text
=ROOTS.BRENT(0, 2)
```

The cell shows `1.41421356237`.

**Method:** Brent's method: it mixes interpolation with bisection, so it is quick and safe.

### `toms748`

**In plain words:** Finds a root in an interval with few calls of your function. Use it when each call is slow or costly.

**Call:** `=ROOTS.TOMS748(a, b)`. Type it in a cell. The cell shows the root. The function solves the built-in problem `x * x - 2`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number (cell or value) | U | One end of the interval | Finite |
| `b` | number (cell or value) | U | The other end of the interval | Finite; `f` must change sign between `a` and `b` |

**Result:** One number (unit U): the root. The cell shows 12 significant digits.

**Errors:**

| Cell error | Cause | How to fix it |
|---|---|---|
| `#NUM!` (`invalid input (no_sign_change)`) | The function has the same sign at both ends | Choose an interval where the sign changes |
| `#NUM!` (`invalid input (invalid_input)`) | An input is not finite | Give finite numbers |
| `#VALUE!` (`roots error (<code>)`) | The search stopped for another reason, for example `iteration_limit` | Choose a better interval |

**Example:**

```text
=ROOTS.TOMS748(0, 2)
```

The cell shows `1.41421356237`.

**Method:** The TOMS 748 method: it uses interpolation steps and keeps a bracket around the root.

### `chandrupatla`

**In plain words:** Finds a root in an interval with a good mix of speed and safety. Use it when you want a method that is quick on smooth functions and still safe on hard ones.

**Call:** `=ROOTS.CHANDRUPATLA(a, b)`. Type it in a cell. The cell shows the root. The function solves the built-in problem `x * x - 2`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number (cell or value) | U | One end of the interval | Finite |
| `b` | number (cell or value) | U | The other end of the interval | Finite; `f` must change sign between `a` and `b` |

**Result:** One number (unit U): the root. The cell shows 12 significant digits.

**Errors:**

| Cell error | Cause | How to fix it |
|---|---|---|
| `#NUM!` (`invalid input (no_sign_change)`) | The function has the same sign at both ends | Choose an interval where the sign changes |
| `#NUM!` (`invalid input (invalid_input)`) | An input is not finite | Give finite numbers |
| `#VALUE!` (`roots error (<code>)`) | The search stopped for another reason, for example `iteration_limit` | Choose a better interval |

**Example:**

```text
=ROOTS.CHANDRUPATLA(0, 2)
```

The cell shows `1.41421356237`.

**Method:** Chandrupatla's method: it picks an interpolation step or a bisection step in each round.

### `itp`

**In plain words:** Finds a root in an interval and bounds the work that it needs. Use it when you want a fast method with a firm limit on the number of steps.

**Call:** `=ROOTS.ITP(a, b)`. Type it in a cell. The cell shows the root. The function solves the built-in problem `x * x - 2`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number (cell or value) | U | One end of the interval | Finite |
| `b` | number (cell or value) | U | The other end of the interval | Finite; `f` must change sign between `a` and `b` |

**Result:** One number (unit U): the root. The cell shows 12 significant digits.

**Errors:**

| Cell error | Cause | How to fix it |
|---|---|---|
| `#NUM!` (`invalid input (no_sign_change)`) | The function has the same sign at both ends | Choose an interval where the sign changes |
| `#NUM!` (`invalid input (invalid_input)`) | An input is not finite | Give finite numbers |
| `#VALUE!` (`roots error (<code>)`) | The search stopped for another reason, for example `iteration_limit` | Choose a better interval |

**Example:**

```text
=ROOTS.ITP(0, 2)
```

The cell shows `1.41421356237`.

**Method:** The ITP method: it interpolates, truncates and projects, and so it bounds the number of steps.

### `ridders`

**In plain words:** Finds a root in an interval with a smooth, steady search. Use it when the function is smooth and you want a simple method that is faster than halving.

**Call:** `=ROOTS.RIDDERS(a, b)`. Type it in a cell. The cell shows the root. The function solves the built-in problem `x * x - 2`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number (cell or value) | U | One end of the interval | Finite |
| `b` | number (cell or value) | U | The other end of the interval | Finite; `f` must change sign between `a` and `b` |

**Result:** One number (unit U): the root. The cell shows 12 significant digits.

**Errors:**

| Cell error | Cause | How to fix it |
|---|---|---|
| `#NUM!` (`invalid input (no_sign_change)`) | The function has the same sign at both ends | Choose an interval where the sign changes |
| `#NUM!` (`invalid input (invalid_input)`) | An input is not finite | Give finite numbers |
| `#VALUE!` (`roots error (<code>)`) | The search stopped for another reason, for example `iteration_limit` | Choose a better interval |

**Example:**

```text
=ROOTS.RIDDERS(0, 2)
```

The cell shows `1.41421356237`.

**Method:** Ridders' method: it fits an exponential curve through three points to find the next point.

### `newton`

**In plain words:** Finds a root when you can also give the slope of the function. Use it when the slope is easy to write and you have a good first guess.

**Call:** `=ROOTS.NEWTON(a, b, x0)`. Type it in a cell. The cell shows the root. The function solves the built-in problem `x * x - 2`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number (cell or value) | U | One end of the interval | Finite |
| `b` | number (cell or value) | U | The other end of the interval | Finite; `f` must change sign between `a` and `b` |
| `x0` | number (cell or value) | U | The first guess | Finite; inside the closed interval |

**Result:** One number (unit U): the root. The cell shows 12 significant digits.

**Errors:**

| Cell error | Cause | How to fix it |
|---|---|---|
| `#NUM!` (`invalid input (no_sign_change)`) | The function has the same sign at both ends | Choose an interval where the sign changes |
| `#NUM!` (`invalid input (invalid_input)`) | An input is not finite, or `x0` is outside the interval | Give finite numbers and put `x0` between `a` and `b` |
| `#VALUE!` (`roots error (<code>)`) | The search stopped for another reason, for example `iteration_limit` | Choose a better interval |

**Example:**

```text
=ROOTS.NEWTON(0, 2, 1)
```

The cell shows `1.41421356237`.

**Method:** Newton's method: it follows the tangent line, and it uses bisection when a step is refused.

### `halley`

**In plain words:** Finds a root when you can give the slope and the slope of the slope. Use it when both are easy to write and you want fewer steps.

**Call:** `=ROOTS.HALLEY(a, b, x0)`. Type it in a cell. The cell shows the root. The function solves the built-in problem `x * x - 2`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number (cell or value) | U | One end of the interval | Finite |
| `b` | number (cell or value) | U | The other end of the interval | Finite; `f` must change sign between `a` and `b` |
| `x0` | number (cell or value) | U | The first guess | Finite; inside the closed interval |

**Result:** One number (unit U): the root. The cell shows 12 significant digits.

**Errors:**

| Cell error | Cause | How to fix it |
|---|---|---|
| `#NUM!` (`invalid input (no_sign_change)`) | The function has the same sign at both ends | Choose an interval where the sign changes |
| `#NUM!` (`invalid input (invalid_input)`) | An input is not finite, or `x0` is outside the interval | Give finite numbers and put `x0` between `a` and `b` |
| `#VALUE!` (`roots error (<code>)`) | The search stopped for another reason, for example `iteration_limit` | Choose a better interval |

**Example:**

```text
=ROOTS.HALLEY(0, 2, 1)
```

The cell shows `1.41421356237`.

**Method:** Halley's method: it uses the slope and the slope of the slope, and it uses bisection when a step is refused.

## Errors

| Cause | Excel error | Message (hover text) |
|---|---|---|
| `no_sign_change` or `invalid_input` | `#NUM!` | `invalid input (<code>)` |
| Any other status of the wrapper | `#VALUE!` | `roots error (<code>)` |

Excel shows the message when you hover over the cell. `#N/A` is not used by the current functions.

## Number types

All numbers are `f64`: decimal numbers with about 15 to 16 correct digits. A cell holds one number. Excel has no `f32` form.

## Accuracy

The solvers stop when the interval is smaller than the tolerance. The cells above show 12 significant digits. The library does not check units.

## Release notes

Nothing is on AppSource and nothing is on npm yet. The XLL add-in follows later.

## Help

Read the [WebAssembly page](wasm.md) for the module, and the [function list](pages/functions.md) for the methods. Report a fault on the issue page of the [repository](https://github.com/ricemath/ricemath-roots).

## Technical notes

The `excel/` member is an Office.js add-in over the [wasm module](wasm.md). One shared runtime page (`excel/src/functions.html`) loads `excel/src/register.ts`. That file fetches the wasm module, calls `setEngine`, and associates every id of `excel/generated/functions.json` with its implementation. The file is generated from the JSDoc by `excel/tools/addin.mjs`, and the gate checks it. At this head it lists no function yet, so the names above are the planned Excel names. The solving work is Rust: the `ricemath-roots-wasm` crate forwards through the C API.

The gate checks this page with `excel/tests/docs.test.ts` and `tools/check_pages.py`. The test runs `excel/examples/example.ts`, compares the output with the block above, and checks the example of each function.

The source:

```ts
import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/roots.js";
import type { Fn, Root } from "../../wasm/js/roots.d.ts";
import { call, engine, setEngine } from "../src/engine.ts";
import { polynomialRoots, quadraticRoots } from "../src/functions.ts";

const path = process.argv[2];
if (path === undefined) {
  throw new Error("usage: example.ts <module.wasm>");
}
setEngine(await load(readFileSync(path)));

const square: Fn = (x) => x * x - 2;
const rows: [string, () => Root][] = [
  ["=ROOTS.BISECT(0, 2)", () => engine().f64.bisect(square, 0, 2)],
  ["=ROOTS.BRENT(0, 2)", () => engine().f64.brent(square, 0, 2)],
  ["=ROOTS.TOMS748(0, 2)", () => engine().f64.toms748(square, 0, 2)],
  ["=ROOTS.NEWTON(0, 2, 1)", () => engine().f64.newton((x) => [x * x - 2, 2 * x], 0, 2, 1)],
  ["=ROOTS.HALLEY(0, 2, 1)", () => engine().f64.halley((x) => [x * x - 2, 2 * x, 2], 0, 2, 1)],
  ["=ROOTS.BRENT(2, 3)", () => engine().f64.brent(square, 2, 3)],
  ["=ROOTS.BISECT(0, 2, 1)", () => engine().f64.bisect(square, 0, 2, { maxIter: 1 })],
];

console.log("formula | cell");
for (const [formula, run] of rows) {
  let cell: string;
  try {
    cell = call(run).root.toPrecision(12);
  } catch (e) {
    cell = e instanceof Error ? e.message : String(e);
  }
  console.log(`${formula} | ${cell}`);
}

const spills: [string, () => number[][]][] = [
  ["=ROOTS.QUADRATIC_ROOTS(1, -3, 2)", () => quadraticRoots(1, -3, 2)],
  ["=ROOTS.POLYNOMIAL_ROOTS(A1:C1)", () => polynomialRoots([[5, 2, 1]])],
];
for (const [formula, run] of spills) {
  const text = run()
    .map((row) => row.map((v) => v.toFixed(6)).join(" "))
    .join("; ");
  console.log(`${formula} | ${text}`);
}
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
