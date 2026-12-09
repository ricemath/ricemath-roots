# @ricemath/roots

This package finds a root of a real function in a bracket [a, b]. It has bisect, Brent, TOMS 748, Chandrupatla, ITP, Ridders, Newton and Halley solvers, in f64 and f32. Every number comes from the packaged `.wasm` file. The JavaScript wrapper only passes your function to the module.

## Install

```sh
npm install @ricemath/roots
```

Use Node 22 or later. The package is an ES module only.

## Example (Node)

```js
import { load, RootsError } from '@ricemath/roots';

const roots = await load();
const cubic = x => x * x * x - 2 * x - 5;
const brent = roots.f64.brent(cubic, 2, 3);
console.log(brent.root.toPrecision(15), brent.evaluations, brent.stop);
// => 2.09455148154275 19 tolerance
const newton = roots.f64.newton(x => [x * x - 2, 2 * x], 0, 2, 1);
console.log(newton.root.toPrecision(15), newton.evaluations, newton.stop);
// => 1.41421356237309 38 tolerance
try {
  roots.f64.bisect(x => x * x + 1, -1, 1);
} catch (error) {
  if (!(error instanceof RootsError)) throw error;
  console.log(error.status, error.code);
  // => 1 no_sign_change
}
```

## Example (browser)

Call `load()` with no argument. In a browser, it fetches `roots.wasm` from the same folder as `roots.js`. In Node, it reads that file.

A bundler can move the file. Then fetch the bytes yourself and pass them to `load`. You can also pass a compiled `WebAssembly.Module`.

```js
import { load } from '@ricemath/roots';

const bytes = await (await fetch('/assets/roots.wasm')).arrayBuffer();
const roots = await load(bytes);
```

## Functions

`load()` returns `{ version, exports, f64, f32 }`. The objects `f64` and `f32` have the same functions.

| Function | Use |
|---|---|
| `defaults()` | Returns the default `xtol`, `rtol` and `maxIter`. |
| `bisect(f, a, b, options?)` | Bisection on the bracket. |
| `brent(f, a, b, options?)` | Brent method. |
| `toms748(f, a, b, options?)` | TOMS 748 method. |
| `chandrupatla(f, a, b, options?)` | Chandrupatla method. |
| `itp(f, a, b, options?)` | ITP method. |
| `ridders(f, a, b, options?)` | Ridders method. |
| `newton(f, a, b, x0, options?)` | Safeguarded Newton. `f(x)` returns `[value, d1]`. |
| `halley(f, a, b, x0, options?)` | Safeguarded Halley. `f(x)` returns `[value, d1, d2]`. |
| `expandBracket(f, a, b, factor, maxSteps)` | Widens a bracket until the sign changes. |

A solver returns `{ root, value, lo, hi, iterations, evaluations, stop }`. The field `stop` is `none`, `exact_zero`, `tolerance` or `no_progress`. `expandBracket` returns `{ lo, hi, fLo, fHi, evaluations }`.

## Errors

A failure throws `RootsError`. It has a numeric `status`, a `code` (the name of the status in the module) and the message `<code> (status <status>)`.

| Status | Name in `STATUS` |
|---|---|
| 1 | `NO_SIGN_CHANGE` |
| 2 | `NON_FINITE_VALUE` |
| 3 | `INVALID_INPUT` |
| 4 | `ITERATION_LIMIT` |
| 5 | `NULL_POINTER` |
| 6 | `PANIC` |
| 7 | `UNKNOWN_ERROR` |
| 100 | `UNKNOWN_METHOD` |

Only status 4 sets `partial` to the root found so far. For other statuses, `partial` is null. A Rust panic is a `WebAssembly.RuntimeError`, not a `RootsError`. An exception that your function throws is thrown again after the call.

## Numbers and accuracy

All values are JavaScript numbers. The f32 functions round their arguments and the outputs of your function to f32. `maxIter` and `maxSteps` must be integers from 0 to 4294967295. Missing options use `defaults()`.

The results of the module have the same bits as the Rust crate. The repository replays 204 test problems in f64 and f32 and compares every bit. One instance serves one thread.

## Documentation

Read the full document at https://github.com/ricemath/ricemath-roots/blob/HEAD/docs/wasm.md

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` in the package.
