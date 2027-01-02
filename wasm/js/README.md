# @ricemath/roots, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-roots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-roots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-roots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-roots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-roots/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-roots/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-roots/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-roots/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-roots/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-roots/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-roots/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-roots/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-roots/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-roots/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-roots/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-roots/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-roots/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-roots/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-roots/blob/main/blood/README.md)

Many problems ask this question: for which input does a calculation give zero? This library answers it. The answer is called a root. For example, you know the balance of a loan after 12 months, and you want the interest rate that makes the balance zero. You write the calculation as a function. You give the library an interval where the answer must be. It returns the number that you want. Engineers, scientists and programmers use it. It works in Rust, and the pages of other languages show the same functions.

This package is the JavaScript and TypeScript version. It has bisect, Brent, TOMS 748, Chandrupatla, ITP, Ridders, Newton and Halley solvers, in double precision (`f64`) and single precision (`f32`). Every number comes from the packaged `.wasm` file (a small binary program that runs in Node and in the browser). The JavaScript code only passes your function to that file. The package has type declarations for TypeScript.

## Install

```sh
npm install @ricemath/roots
```

- Version: 0.1.1 (npm, 2026-12-11).
- Node 22 or later. A browser that supports ES modules and WebAssembly.
- The package is an ES module only. Use `import`, not `require`.

Import line:

```js
import { load, RootsError } from '@ricemath/roots';
```

In Node, `load()` reads `roots.wasm` from the package folder. In a browser, `load()` fetches `roots.wasm` from the same folder as `roots.js`. A bundler can move the file. Then fetch the bytes yourself and pass them to `load`. You can also pass a compiled `WebAssembly.Module`.

```js
import { load } from '@ricemath/roots';

const bytes = await (await fetch('/assets/roots.wasm')).arrayBuffer();
const roots = await load(bytes);
```

## Quick start

A program that gets a result. Save it as `result.mjs` and run `node result.mjs`.

```js
import { load } from '@ricemath/roots';

const roots = await load();
const cubic = x => x * x * x - 2 * x - 5;
const r = roots.f64.brent(cubic, 2, 3);
console.log(r.root.toPrecision(15), r.evaluations, r.stop);
// => 2.09455148154275 19 tolerance
```

A program that shows an error. A failure throws `RootsError`.

```js
import { load, RootsError } from '@ricemath/roots';

const roots = await load();
try {
  roots.f64.bisect(x => x * x + 1, -1, 1);
} catch (error) {
  if (!(error instanceof RootsError)) throw error;
  console.log(error.status, error.code);
  // => 1 no_sign_change
}
```

Use `load(source, { simdSource, simd: 'auto' })` to supply an optional SIMD128
candidate. Both sources accept bytes or a compiled module. Auto checks SIMD128
with `WebAssembly.validate()` and uses the normal source when the check fails.
`simd: 'off'` forces the normal build; `simd: 'on'` requires a candidate and SIMD128
support. Invalid options throw `TypeError`; unavailable forced SIMD128 throws `Error`.
Loading has no physical units. The returned solver object has the same API for both
builds. The package ships one normal build; the measured pilot did not reach 1.2x.

This example forces the normal build and solves the dimensionless function `f(x) = x`:

```js
import { load } from '@ricemath/roots';
const roots = await load(undefined, { simd: 'off' });
console.log(roots.f64.bisect(x => x, -1, 1).root);
// => 0
```

## TypeScript

The package has its own type declarations (`roots.d.ts`). You need no `@types` package. In `tsconfig.json` use `"module": "nodenext"` and `"moduleResolution": "nodenext"` (or `bundler`). In `package.json` use `"type": "module"`.

Install:

```sh
npm install @ricemath/roots
npm install --save-dev typescript
```

Load the module, call one solver and handle an error. The types `Root` and `Roots` come from the package. A failure throws `RootsError`.

```ts
import { load, RootsError } from '@ricemath/roots';
import type { Root, Roots } from '@ricemath/roots';

const roots: Roots = await load();
const cubic = (x: number): number => x * x * x - 2 * x - 5;
const r: Root = roots.f64.brent(cubic, 2, 3);
console.log(r.root.toPrecision(15), r.evaluations, r.stop);
// => 2.09455148154275 19 tolerance
try {
  roots.f64.bisect((x: number) => x * x + 1, -1, 1);
} catch (error) {
  if (!(error instanceof RootsError)) throw error;
  console.log(error.status, error.code);
  // => 1 no_sign_change
}
```

Compile with `npx tsc` and run the result with `node`.

## Functions

`load()` returns `{ version, exports, f64, f32 }`. The objects `f64` and `f32` have the same functions. In the tables below, U is the unit of the input `x` and V is the unit of the output of your function. The library does not check units.

- A **bracket** is an interval `[a, b]` where your function has a different sign at each end. A continuous function must be zero somewhere inside it.
- A **root** is an input for which your function gives zero.
- **Tolerance** says how small the final bracket must be. A smaller tolerance gives a more exact root and needs more calls of your function.

Each example below assumes `import { load, RootsError } from '@ricemath/roots'; const roots = await load();` at the top. A test runs each example and compares the lines that start with `// =>`.

| Function | Call | Use |
|---|---|---|
| [`defaults`](#defaults) | `defaults()` | Returns the default settings. |
| [`bisect`](#bisect) | `bisect(f, a, b, options?)` | Finds a root by cutting the interval in half again and again. |
| [`brent`](#brent) | `brent(f, a, b, options?)` | Finds a root in an interval quickly and safely. |
| [`toms748`](#toms748) | `toms748(f, a, b, options?)` | Finds a root in an interval with few calls of your function. |
| [`chandrupatla`](#chandrupatla) | `chandrupatla(f, a, b, options?)` | Finds a root in an interval with a good mix of speed and safety. |
| [`itp`](#itp) | `itp(f, a, b, options?)` | Finds a root in an interval and bounds the work that it needs. |
| [`ridders`](#ridders) | `ridders(f, a, b, options?)` | Finds a root in an interval with a smooth, steady search. |
| [`newton`](#newton) | `newton(f, a, b, x0, options?)` | Finds a root when you can also give the slope of the function. |
| [`halley`](#halley) | `halley(f, a, b, x0, options?)` | Finds a root when you can give the slope and the slope of the slope. |
| [`expandBracket`](#expandbracket) | `expandBracket(f, a, b, factor, maxSteps)` | Looks for an interval with a sign change when you only know a place to start. |

Not in this language: attach_derivative

### `defaults`

- **Call:** `roots.f64.defaults()`, or `roots.f32.defaults()` for single precision.
- **Inputs:** none.
- **Result:** An object with `xtol` (unit U), `rtol` (no unit) and `maxIter` (count). A solver uses these settings when you give no options.
- **Errors:** none.
- **Example:**

```js
const d = roots.f64.defaults();
console.log(d.xtol, d.rtol, d.maxIter);
// => 2e-12 8.881784197001252e-16 100
```

### `bisect`

- **In plain words:** Finds a root by cutting the interval in half again and again. Use it when you want the simplest and most certain method. It is slow, but it always works on a valid bracket.

- **Call:** `roots.f64.bisect(f, a, b, options?)`. The same function is `roots.f32.bisect` for single precision: it rounds the ends and the values that your function returns to `f32`. The result fields are still JavaScript numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `(x: number) => number` | U in, V out | Your function. | Must return a finite number. |
| `a`, `b` | `number` | U | The two ends of the bracket. | Finite. `f` must change sign between them. Any order for the bracketing solvers. |
| `options` | `{ xtol?, rtol?, maxIter? }` | `xtol`: U; `rtol`: none; `maxIter`: count | The settings. A missing field uses `defaults()`. | `xtol` and `rtol` are finite and at least 0. `maxIter` is an integer from 1 to 4294967295. |

- **Result:** A `Root` object with these fields: `root` (number, unit U: the root); `value` (number, unit V: the value of `f` at `root`); `lo` and `hi` (numbers, unit U: the final bracket); `iterations` and `evaluations` (integers: the rounds, and the calls of your function); `stop` (string: `none`, `exact_zero`, `tolerance` or `no_progress`).
- **Errors:** each one is a `RootsError` that has this `code`:
  - `no_sign_change`: `f(a)` and `f(b)` have the same sign. Give a bracket with a sign change, or call `expandBracket` first.
  - `non_finite_value`: your function returned NaN or infinity. Correct the function.
  - `invalid_input`: an end or an option is not valid. Give finite ends and valid options.
  - `iteration_limit`: the search used `maxIter` iterations. Raise `maxIter` or the tolerance. The best estimate is in `error.partial`.
- **Example:**

```js
const cubic = x => x * x * x - 2 * x - 5;
const r = roots.f64.bisect(cubic, 2, 3);
console.log(r.root.toPrecision(15), r.evaluations, r.stop);
// => 2.09455148154302 41 tolerance
const s = roots.f32.bisect(cubic, 2, 3);
console.log(s.root.toPrecision(6), s.evaluations, s.stop);
// => 2.09455 22 tolerance
```

- **Method:** Bisection: it halves the interval and keeps the half with the sign change.

### `brent`

- **In plain words:** Finds a root in an interval quickly and safely. Use it as your first choice when you have a bracket and no derivative.

- **Call:** `roots.f64.brent(f, a, b, options?)`. The same function is `roots.f32.brent` for single precision: it rounds the ends and the values that your function returns to `f32`. The result fields are still JavaScript numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `(x: number) => number` | U in, V out | Your function. | Must return a finite number. |
| `a`, `b` | `number` | U | The two ends of the bracket. | Finite. `f` must change sign between them. Any order for the bracketing solvers. |
| `options` | `{ xtol?, rtol?, maxIter? }` | `xtol`: U; `rtol`: none; `maxIter`: count | The settings. A missing field uses `defaults()`. | `xtol` and `rtol` are finite and at least 0. `maxIter` is an integer from 1 to 4294967295. |

- **Result:** A `Root` object with these fields: `root` (number, unit U: the root); `value` (number, unit V: the value of `f` at `root`); `lo` and `hi` (numbers, unit U: the final bracket); `iterations` and `evaluations` (integers: the rounds, and the calls of your function); `stop` (string: `none`, `exact_zero`, `tolerance` or `no_progress`).
- **Errors:** each one is a `RootsError` that has this `code`:
  - `no_sign_change`: `f(a)` and `f(b)` have the same sign. Give a bracket with a sign change, or call `expandBracket` first.
  - `non_finite_value`: your function returned NaN or infinity. Correct the function.
  - `invalid_input`: an end or an option is not valid. Give finite ends and valid options.
  - `iteration_limit`: the search used `maxIter` iterations. Raise `maxIter` or the tolerance. The best estimate is in `error.partial`.
- **Example:**

```js
const cubic = x => x * x * x - 2 * x - 5;
const r = roots.f64.brent(cubic, 2, 3);
console.log(r.root.toPrecision(15), r.evaluations, r.stop);
// => 2.09455148154275 19 tolerance
const s = roots.f32.brent(cubic, 2, 3);
console.log(s.root.toPrecision(6), s.evaluations, s.stop);
// => 2.09455 14 tolerance
```

- **Method:** Brent's method: it uses interpolation and falls back to halving when the interpolation is poor.

### `toms748`

- **In plain words:** Finds a root in an interval with few calls of your function. Use it when each call is slow or costly.

- **Call:** `roots.f64.toms748(f, a, b, options?)`. The same function is `roots.f32.toms748` for single precision: it rounds the ends and the values that your function returns to `f32`. The result fields are still JavaScript numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `(x: number) => number` | U in, V out | Your function. | Must return a finite number. |
| `a`, `b` | `number` | U | The two ends of the bracket. | Finite. `f` must change sign between them. Any order for the bracketing solvers. |
| `options` | `{ xtol?, rtol?, maxIter? }` | `xtol`: U; `rtol`: none; `maxIter`: count | The settings. A missing field uses `defaults()`. | `xtol` and `rtol` are finite and at least 0. `maxIter` is an integer from 1 to 4294967295. |

- **Result:** A `Root` object with these fields: `root` (number, unit U: the root); `value` (number, unit V: the value of `f` at `root`); `lo` and `hi` (numbers, unit U: the final bracket); `iterations` and `evaluations` (integers: the rounds, and the calls of your function); `stop` (string: `none`, `exact_zero`, `tolerance` or `no_progress`).
- **Errors:** each one is a `RootsError` that has this `code`:
  - `no_sign_change`: `f(a)` and `f(b)` have the same sign. Give a bracket with a sign change, or call `expandBracket` first.
  - `non_finite_value`: your function returned NaN or infinity. Correct the function.
  - `invalid_input`: an end or an option is not valid. Give finite ends and valid options.
  - `iteration_limit`: the search used `maxIter` iterations. Raise `maxIter` or the tolerance. The best estimate is in `error.partial`.
- **Example:**

```js
const cubic = x => x * x * x - 2 * x - 5;
const r = roots.f64.toms748(cubic, 2, 3);
console.log(r.root.toPrecision(15), r.evaluations, r.stop);
// => 2.09455148154233 10 tolerance
const s = roots.f32.toms748(cubic, 2, 3);
console.log(s.root.toPrecision(6), s.evaluations, s.stop);
// => 2.09455 8 tolerance
```

- **Method:** TOMS 748: it uses higher-order interpolation inside the bracket and keeps the bracket valid.

### `chandrupatla`

- **In plain words:** Finds a root in an interval with a good mix of speed and safety. Use it when you want a method that is quick on smooth functions and still safe on hard ones.

- **Call:** `roots.f64.chandrupatla(f, a, b, options?)`. The same function is `roots.f32.chandrupatla` for single precision: it rounds the ends and the values that your function returns to `f32`. The result fields are still JavaScript numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `(x: number) => number` | U in, V out | Your function. | Must return a finite number. |
| `a`, `b` | `number` | U | The two ends of the bracket. | Finite. `f` must change sign between them. Any order for the bracketing solvers. |
| `options` | `{ xtol?, rtol?, maxIter? }` | `xtol`: U; `rtol`: none; `maxIter`: count | The settings. A missing field uses `defaults()`. | `xtol` and `rtol` are finite and at least 0. `maxIter` is an integer from 1 to 4294967295. |

- **Result:** A `Root` object with these fields: `root` (number, unit U: the root); `value` (number, unit V: the value of `f` at `root`); `lo` and `hi` (numbers, unit U: the final bracket); `iterations` and `evaluations` (integers: the rounds, and the calls of your function); `stop` (string: `none`, `exact_zero`, `tolerance` or `no_progress`).
- **Errors:** each one is a `RootsError` that has this `code`:
  - `no_sign_change`: `f(a)` and `f(b)` have the same sign. Give a bracket with a sign change, or call `expandBracket` first.
  - `non_finite_value`: your function returned NaN or infinity. Correct the function.
  - `invalid_input`: an end or an option is not valid. Give finite ends and valid options.
  - `iteration_limit`: the search used `maxIter` iterations. Raise `maxIter` or the tolerance. The best estimate is in `error.partial`.
- **Example:**

```js
const cubic = x => x * x * x - 2 * x - 5;
const r = roots.f64.chandrupatla(cubic, 2, 3);
console.log(r.root.toPrecision(15), r.evaluations, r.stop);
// => 2.09455148154263 8 tolerance
const s = roots.f32.chandrupatla(cubic, 2, 3);
console.log(s.root.toPrecision(6), s.evaluations, s.stop);
// => 2.09455 7 tolerance
```

- **Method:** Chandrupatla's method: it uses quadratic interpolation and falls back to halving.

### `itp`

- **In plain words:** Finds a root in an interval and bounds the work that it needs. Use it when you want a fast method with a firm limit on the number of steps.

- **Call:** `roots.f64.itp(f, a, b, options?)`. The same function is `roots.f32.itp` for single precision: it rounds the ends and the values that your function returns to `f32`. The result fields are still JavaScript numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `(x: number) => number` | U in, V out | Your function. | Must return a finite number. |
| `a`, `b` | `number` | U | The two ends of the bracket. | Finite. `f` must change sign between them. Any order for the bracketing solvers. |
| `options` | `{ xtol?, rtol?, maxIter? }` | `xtol`: U; `rtol`: none; `maxIter`: count | The settings. A missing field uses `defaults()`. | `xtol` and `rtol` are finite and at least 0. `maxIter` is an integer from 1 to 4294967295. |

- **Result:** A `Root` object with these fields: `root` (number, unit U: the root); `value` (number, unit V: the value of `f` at `root`); `lo` and `hi` (numbers, unit U: the final bracket); `iterations` and `evaluations` (integers: the rounds, and the calls of your function); `stop` (string: `none`, `exact_zero`, `tolerance` or `no_progress`).
- **Errors:** each one is a `RootsError` that has this `code`:
  - `no_sign_change`: `f(a)` and `f(b)` have the same sign. Give a bracket with a sign change, or call `expandBracket` first.
  - `non_finite_value`: your function returned NaN or infinity. Correct the function.
  - `invalid_input`: an end or an option is not valid. Give finite ends and valid options.
  - `iteration_limit`: the search used `maxIter` iterations. Raise `maxIter` or the tolerance. The best estimate is in `error.partial`.
- **Example:**

```js
const cubic = x => x * x * x - 2 * x - 5;
const r = roots.f64.itp(cubic, 2, 3);
console.log(r.root.toPrecision(15), r.evaluations, r.stop);
// => 2.09455148154233 11 tolerance
const s = roots.f32.itp(cubic, 2, 3);
console.log(s.root.toPrecision(6), s.evaluations, s.stop);
// => 2.09455 8 tolerance
```

- **Method:** ITP (interpolate, truncate, project): it interpolates, then moves the guess toward the middle of the interval.

### `ridders`

- **In plain words:** Finds a root in an interval with a smooth, steady search. Use it when the function is smooth and you want a simple method that is faster than halving.

- **Call:** `roots.f64.ridders(f, a, b, options?)`. The same function is `roots.f32.ridders` for single precision: it rounds the ends and the values that your function returns to `f32`. The result fields are still JavaScript numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `(x: number) => number` | U in, V out | Your function. | Must return a finite number. |
| `a`, `b` | `number` | U | The two ends of the bracket. | Finite. `f` must change sign between them. Any order for the bracketing solvers. |
| `options` | `{ xtol?, rtol?, maxIter? }` | `xtol`: U; `rtol`: none; `maxIter`: count | The settings. A missing field uses `defaults()`. | `xtol` and `rtol` are finite and at least 0. `maxIter` is an integer from 1 to 4294967295. |

- **Result:** A `Root` object with these fields: `root` (number, unit U: the root); `value` (number, unit V: the value of `f` at `root`); `lo` and `hi` (numbers, unit U: the final bracket); `iterations` and `evaluations` (integers: the rounds, and the calls of your function); `stop` (string: `none`, `exact_zero`, `tolerance` or `no_progress`).
- **Errors:** each one is a `RootsError` that has this `code`:
  - `no_sign_change`: `f(a)` and `f(b)` have the same sign. Give a bracket with a sign change, or call `expandBracket` first.
  - `non_finite_value`: your function returned NaN or infinity. Correct the function.
  - `invalid_input`: an end or an option is not valid. Give finite ends and valid options.
  - `iteration_limit`: the search used `maxIter` iterations. Raise `maxIter` or the tolerance. The best estimate is in `error.partial`.
- **Example:**

```js
const cubic = x => x * x * x - 2 * x - 5;
const r = roots.f64.ridders(cubic, 2, 3);
console.log(r.root.toPrecision(15), r.evaluations, r.stop);
// => 2.09455148154233 47 tolerance
const s = roots.f32.ridders(cubic, 2, 3);
console.log(s.root.toPrecision(6), s.evaluations, s.stop);
// => 2.09455 12 tolerance
```

- **Method:** Ridders' method: it uses exponential interpolation and keeps a bracket as a safeguard.

### `newton`

- **In plain words:** Finds a root when you can also give the slope of the function. Use it when the slope is easy to write and you have a good first guess.

- **Call:** `roots.f64.newton(f, a, b, x0, options?)`. The same function is `roots.f32.newton` for single precision: it rounds the ends and the values that your function returns to `f32`. The result fields are still JavaScript numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `(x: number) => [number, number]` | U in; V and V per U out | Your function. It returns `[f(x), f'(x)]`. | The value must be finite. A zero or infinite slope is not an error. |
| `a`, `b` | `number` | U | The two ends of the bracket. | Finite. `f` must change sign between them. Any order for the bracketing solvers. |
| `x0` | `number` | U | The first guess. | Finite and inside the closed bracket. |
| `options` | `{ xtol?, rtol?, maxIter? }` | `xtol`: U; `rtol`: none; `maxIter`: count | The settings. A missing field uses `defaults()`. | `xtol` and `rtol` are finite and at least 0. `maxIter` is an integer from 1 to 4294967295. |

- **Result:** A `Root` object with these fields: `root` (number, unit U: the root); `value` (number, unit V: the value of `f` at `root`); `lo` and `hi` (numbers, unit U: the final bracket); `iterations` and `evaluations` (integers: the rounds, and the calls of your function); `stop` (string: `none`, `exact_zero`, `tolerance` or `no_progress`).
- **Errors:** each one is a `RootsError` that has this `code`:
  - `no_sign_change`: `f(a)` and `f(b)` have the same sign. Give a bracket with a sign change, or call `expandBracket` first.
  - `non_finite_value`: your function returned NaN or infinity. Correct the function.
  - `invalid_input`: an end or an option is not valid. Give finite ends and valid options.
  - `iteration_limit`: the search used `maxIter` iterations. Raise `maxIter` or the tolerance. The best estimate is in `error.partial`.
- **Example:**

```js
const cosine = x => [Math.cos(x) - x, -Math.sin(x) - 1];
const r = roots.f64.newton(cosine, 0, 1, 0.5);
console.log(r.root.toPrecision(15), r.evaluations, r.stop);
// => 0.739085133215161 21 exact_zero
const s = roots.f32.newton(cosine, 0, 1, 0.5);
console.log(s.root.toPrecision(6), s.evaluations, s.stop);
// => 0.739085 26 tolerance
```

- **Method:** Newton's method: it follows the tangent line, and it uses bisection when a step is refused.

### `halley`

- **In plain words:** Finds a root when you can give the slope and the slope of the slope. Use it when both are easy to write and you want fewer steps.

- **Call:** `roots.f64.halley(f, a, b, x0, options?)`. The same function is `roots.f32.halley` for single precision: it rounds the ends and the values that your function returns to `f32`. The result fields are still JavaScript numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `(x: number) => [number, number, number]` | U in; V, V per U and V per U squared out | Your function. It returns `[f(x), f'(x), f''(x)]`. | The value must be finite. A zero or infinite derivative is not an error. |
| `a`, `b` | `number` | U | The two ends of the bracket. | Finite. `f` must change sign between them. Any order for the bracketing solvers. |
| `x0` | `number` | U | The first guess. | Finite and inside the closed bracket. |
| `options` | `{ xtol?, rtol?, maxIter? }` | `xtol`: U; `rtol`: none; `maxIter`: count | The settings. A missing field uses `defaults()`. | `xtol` and `rtol` are finite and at least 0. `maxIter` is an integer from 1 to 4294967295. |

- **Result:** A `Root` object with these fields: `root` (number, unit U: the root); `value` (number, unit V: the value of `f` at `root`); `lo` and `hi` (numbers, unit U: the final bracket); `iterations` and `evaluations` (integers: the rounds, and the calls of your function); `stop` (string: `none`, `exact_zero`, `tolerance` or `no_progress`).
- **Errors:** each one is a `RootsError` that has this `code`:
  - `no_sign_change`: `f(a)` and `f(b)` have the same sign. Give a bracket with a sign change, or call `expandBracket` first.
  - `non_finite_value`: your function returned NaN or infinity. Correct the function.
  - `invalid_input`: an end or an option is not valid. Give finite ends and valid options.
  - `iteration_limit`: the search used `maxIter` iterations. Raise `maxIter` or the tolerance. The best estimate is in `error.partial`.
- **Example:**

```js
const square = x => [x * x - 2, 2 * x, 2];
const r = roots.f64.halley(square, 0, 2, 1);
console.log(r.root.toPrecision(15), r.evaluations, r.stop);
// => 1.41421356237309 10 tolerance
const s = roots.f32.halley(square, 0, 2, 1);
console.log(s.root.toPrecision(6), s.evaluations, s.stop);
// => 1.41421 20 tolerance
```

- **Method:** Halley's method: it uses the first and second derivatives for each step, and it uses bisection when a step is refused.

### `expandBracket`

- **In plain words:** Looks for an interval with a sign change when you only know a place to start. It makes the interval wider again and again, around the same centre. Use it before `brent` or `bisect`.

- **Call:** `roots.f64.expandBracket(f, a, b, factor, maxSteps)`. The same function is `roots.f32.expandBracket` for single precision: it rounds the ends and the values that your function returns to `f32`. The result fields are still JavaScript numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `(x: number) => number` | U in, V out | Your function. | Must return a finite number. |
| `a`, `b` | `number` | U | The start interval. | Finite. Any order. |
| `factor` | `number` | none | How much the width grows at each step. 2 doubles it. | Finite and greater than 1. |
| `maxSteps` | `number` | count | The largest number of widening steps. | Integer from 0 to 4294967295. With 0, only the start interval is checked. |

- **Result:** A `Bracket` object with these fields: `lo` and `hi` (numbers, unit U: the new ends); `fLo` and `fHi` (numbers, unit V: the values there); `evaluations` (integer: the calls of your function). Give `lo` and `hi` to a solver.
- **Errors:** each one is a `RootsError` that has this `code`:
  - `invalid_input`: `factor` is not finite or not greater than 1, or an end is not finite (also after a widening that overflows). Correct the input.
  - `non_finite_value`: your function returned NaN or infinity. Correct the function.
  - `no_sign_change`: no zero and no sign change appeared within `maxSteps`. Raise `maxSteps` or `factor`, or move the start interval.
- **Example:**

```js
const b = roots.f64.expandBracket(x => x - 10, 0, 1, 2, 10);
console.log(b.lo, b.hi, b.fLo, b.fHi, b.evaluations);
// => -15.5 16.5 -25.5 6.5 12
const c = roots.f32.expandBracket(x => x - 10, 0, 1, 2, 10);
console.log(c.lo, c.hi, c.fLo, c.fHi, c.evaluations);
// => -15.5 16.5 -25.5 6.5 12
```

- **Method:** Widening about a fixed centre: each step multiplies the width by `factor`, and it needs two calls of `f`.

### `solveSystem`

- **In plain words:** Finds the root of a small system of nonlinear equations: n equations in n unknowns, with n from 1 to 50. Use it when you have no formula for the Jacobian.

- **Call:** `roots.solveSystem(f, x0, options?)`. Only double precision exists here, because JavaScript numbers are doubles. `roots.systemWorkLen(n)` gives the work memory that the module keeps for n unknowns (`2 n^2 + 11 n`, or 0 for n outside 1 to 50), and `roots.systemDefaults()` gives the default settings.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `(x: number[]) => number[] \| null \| false` | unknowns in, equations out | Your function. It returns the n residuals. `null` or `false` means the point is not allowed. | The values must be finite at the start point. |
| `x0` | `number[]` | unknowns | The start point. | 1 to 50 finite numbers. |
| `options` | `{ fTol?, xTol?, maxEvals?, scale?, step? }` | `fTol`: equations; `xTol`: unknowns; `maxEvals`: count | The settings. A missing field uses `systemDefaults()`. | `fTol` and `xTol` are finite and at least 0. `maxEvals` is at least 1. `scale` and `step` have n finite values above 0. |

- **Result:** A `SystemRoot` object with these fields: `x` (numbers: the root estimate); `f` (numbers: the residuals there); `stop` (string: `residual`, `step`, `no_progress` or `evaluation_limit`); `residual` (the largest absolute residual); `condition` (the condition estimate of the Jacobian); `iterations`, `evaluations`, `jacobianEvaluations` (integers: the steps, and the calls of your functions). The result `no_progress` means that the point may be a local minimum and no root.
- **Errors:** each one is a `RootsError` that has this `code`:
  - `invalid_input`: n is not from 1 to 50, a start value or an option is not valid, your function refuses the start point, or it refuses both difference steps. Correct the input.
  - `non_finite_value`: your function returned NaN or infinity at the start point or in a difference step. Correct the function.
  - An exception that your function throws ends the run, and the same exception comes out of `solveSystem` after the module call has returned. It never crosses the module call. Do not start another system solve inside your function.
- **Example:**

```js
const circle = x => [x[0] * x[0] + x[1] * x[1] - 4, x[0] * x[1] - 1];
const r = roots.solveSystem(circle, [2, 0.5]);
console.log(r.x[0].toPrecision(12), r.x[1].toPrecision(12), r.stop);
// => 1.93185165258 0.517638090205 residual
```

- **Method:** Powell's dogleg method with Broyden updates and a forward difference Jacobian.

### `solveSystemWithJacobian`

- **In plain words:** The same as `solveSystem`, and you give the Jacobian. Use it when the Jacobian is easy to write: it needs fewer calls of `f`.

- **Call:** `roots.solveSystemWithJacobian(f, jac, x0, options?)`.
- **Inputs:** The inputs of `solveSystem`, and `jac`: `(x: number[]) => number[] | null | false`. It returns the row-major n by n Jacobian: entry `i * n + j` is the derivative of equation i by unknown j. `options.step` is not used.
- **Result:** The same as `solveSystem`. The calls of `jac` are in `jacobianEvaluations`.
- **Errors:** The errors of `solveSystem`. Also `invalid_input` when `jac` refuses the point or returns a value that is not finite.
- **Example:**

```js
const circle = x => [x[0] * x[0] + x[1] * x[1] - 4, x[0] * x[1] - 1];
const jac = x => [2 * x[0], 2 * x[1], x[1], x[0]];
const r = roots.solveSystemWithJacobian(circle, jac, [2, 0.5]);
console.log(r.x[0].toPrecision(12), r.x[1].toPrecision(12), r.stop, r.jacobianEvaluations > 0);
// => 1.93185165258 0.517638090205 residual true
```

- **Method:** The method of `solveSystem` with your Jacobian.

Real roots of an integer polynomial: `countRealRoots(c)`, `realRoots(c)` and 10 more functions take the coefficients as `BigInt` or safe integers, constant term first, and refuse other numbers. See [the WebAssembly page](https://github.com/ricemath/ricemath-roots/blob/main/docs/wasm.md) for each function. Example: `roots.countRealRoots([-6, 11, -6, 1])` gives `3`.

## Errors

A failure throws `RootsError`. It has these fields: `status` (a number), `code` (a text, the name of the status in the module), `partial` (a `Root` or null) and the message `<code> (status <status>)`.

| Status | Name in `STATUS` | `code` | Cause | What to correct |
|---|---|---|---|---|
| 1 | `NO_SIGN_CHANGE` | `no_sign_change` | The bracket has no sign change. | Give a bracket where `f(a)` and `f(b)` differ in sign. |
| 2 | `NON_FINITE_VALUE` | `non_finite_value` | Your function returned NaN or infinity. | Correct your function. |
| 3 | `INVALID_INPUT` | `invalid_input` | An end or an option is not valid. | Give finite ends and valid options. |
| 4 | `ITERATION_LIMIT` | `iteration_limit` | The search used `maxIter` iterations. | Raise `maxIter` or the tolerance. |
| 5 | `NULL_POINTER` | `null_pointer` | An internal pointer was null. | Report it as a fault. |
| 6 | `PANIC` | `panic` | The module caught an internal panic. | Report it as a fault. |
| 7 | `UNKNOWN_ERROR` | `unknown_error` | An error that the module does not know. | Report it as a fault. |
| 100 | `UNKNOWN_METHOD` | `unknown_method` | The wrapper asked for a method that the module does not have. | Report it as a fault. |

Only status 4 sets `partial` to the root found so far. For other statuses, `partial` is null. A panic that the module cannot catch is a `WebAssembly.RuntimeError`, not a `RootsError`. An exception that your function throws is thrown again after the call.

## Number types

All values are JavaScript numbers (64-bit floats). The `f32` functions round their arguments, and the outputs of your function, to single precision. `maxIter` and `maxSteps` must be integers from 0 to 4294967295. Missing options use `defaults()`. TypeScript types are in `roots.d.ts`: `Options`, `Root`, `Bracket`, `Solvers`, `Roots` and `RootsError`.

This package has two forms of number: double precision and single precision.

- **Double precision (`f64`):** the functions of `roots.f64`, and the functions of `roots` itself.
- **Single precision (`f32`):** the same solver on the object `roots.f32`. The name does not change; you pick the form with the object. Each number is rounded with `Math.fround`, so a result is a number that has a single-precision value. A bracket that is above the range of `f32` (about 3.4e38) is an error of the kind `invalid_input`, not an infinity.

```js
const cubic = x => x * x * x - 2 * x - 5;
console.log(roots.f32.bisect(cubic, 2, 3).root.toPrecision(6));
// => 2.09455
```

There is no form with exact ratios or with integers for a function of this package. The solvers take a function of yours, and the result of a solver is a root with an error value, so an exact ratio has no meaning there. The functions that count or isolate the roots of an integer polynomial (`countRealRoots` and the others) take `bigint` or safe integers already, and give a count or an interval. The functions with no real number (`systemWorkLen`, `polynomialRootsWorkLen` and the system solvers) have no form of number.

Functions that have an `f32` form in the C library and none here: `quadraticRoots`, `cubicRoots`, `polynomialRoots` and `polynomialRootErrors`. The reason: the WebAssembly module exports only the double-precision form of them, and a wrapper that rounds the result would not give the bits of the C function. Use the `f64` function.

Functions of the list that this package does not have at all, so no `f32` form: `bisect_batch`, `chandrupatla_batch` and `attach_derivative`. They are in the Rust crate only.

## Accuracy

The results of the module have the same bits as the Rust crate. We compared 204 test problems, in `f64` and in `f32`, bit by bit: each root, value, status and count. The largest difference is 0 bits. One loaded instance serves one thread.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-roots/blob/main/CHANGELOG.md).

### 0.1.1 (2026-12-11)

- First release of `@ricemath/roots` on npm.
- It runs the Rust core as WebAssembly in Node and in the browser, with the same results as the Rust crate.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-roots/issues).

## Technical notes

The full maintainer document is [docs/wasm.md](https://github.com/ricemath/ricemath-roots/blob/main/docs/wasm.md). It describes the module ABI, the build and the checks. The package files are `roots.js`, `roots.d.ts`, `roots.wasm`, `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`. The repository checks the module with a replay of the 204 catalog problems and with the tests of this page. The gate compiles the example in the TypeScript section and runs it on the built module.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
