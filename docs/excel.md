# Excel
The `excel/` member is an Office.js add-in. It exposes the roots solvers as custom functions in the namespace `ROOTS`, over the [wasm module](wasm.md).

## Status

Nothing is published: no AppSource page and no npm package. The XLL chain follows in later rows.
At this head `excel/generated/functions.json` lists no function yet, so the table below gives the planned Excel names.
The names follow the methods of the [JavaScript wrapper](../wasm/js/README.md). The ids of `functions.json` replace them when that file has entries.

## Functions

All functions use the namespace `ROOTS` and double precision only (`f64`). Excel has no `f32` form.
Units: U is the unit of `x`, V is the unit of `f(x)`. The crate assigns no physical units.

| Excel name | Arguments | Rust function |
|---|---|---|
| `ROOTS.BISECT` | `a`, `b` (unit U, finite) | `bisect` |
| `ROOTS.BRENT` | `a`, `b` (unit U, finite) | `brent` |
| `ROOTS.TOMS748` | `a`, `b` (unit U, finite) | `toms748` |
| `ROOTS.CHANDRUPATLA` | `a`, `b` (unit U, finite) | `chandrupatla` |
| `ROOTS.ITP` | `a`, `b` (unit U, finite) | `itp` |
| `ROOTS.RIDDERS` | `a`, `b` (unit U, finite) | `ridders` |
| `ROOTS.NEWTON` | `a`, `b`, `x0` (unit U, `x0` inside the closed interval) | `newton` |
| `ROOTS.HALLEY` | `a`, `b`, `x0` (unit U, `x0` inside the closed interval) | `halley` |

A cell cannot hold a callback. The solvers of the wrapper take a JavaScript function, so a function with no built-in problem has no Excel form.
`attach_derivative` takes a dual number and the wrapper does not export it: it has no Excel form either.
The batch functions and `Options` methods have no Excel form.

## Errors

| Cause | Excel error | Message (hover text) |
|---|---|---|
| `no_sign_change` or `invalid_input` | `#NUM!` | `invalid input (<code>)` |
| Any other status of the wrapper | `#VALUE!` | `roots error (<code>)` |

Excel shows the message when you hover over the cell. `#N/A` is not used by the current functions.

## How it works

One shared runtime page (`excel/src/functions.html`) loads `excel/src/register.ts`. That file fetches the wasm module, calls `setEngine`, and associates every id of `functions.json` with its implementation.
`excel/generated/functions.json` is generated from the JSDoc of the functions by `excel/tools/addin.mjs`. The gate checks that it matches.
The solving work is Rust: the module is the `ricemath-roots-wasm` crate, which forwards through the C API.

## Build and sideload

These are owner steps. The gate does not run them. The URLs in the manifest are placeholders.

1. Build the add-in: `node excel/tools/addin.mjs build target/excel/dist`.
2. Serve `target/excel/dist` over HTTPS on `localhost:3000`.
3. In Excel choose Insert > Add-ins > Upload My Add-in and pick the manifest.
4. The online `office-addin-manifest validate` is an owner check.

## Lint and tests

The gate runs these steps: the `functions.json` check, `tsc --strict --noEmit`, `eslint` (typescript-eslint strict) with `prettier --check`, the manifest check, the Node tests over the wasm module, and the add-in build.
The host tools live in a prefix. Install them with:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

A lint exception has this form, with a reason after `--`:

```ts
// eslint-disable-next-line @typescript-eslint/no-explicit-any -- the reason
```

Run the tests with `RICEMATH_ROOTS_WASM=<module> node --experimental-strip-types --test excel/tests/*.test.ts`.

## Example

The script `excel/examples/example.ts` takes the path of the wasm module. It prints the cells that an Excel user sees: five values with 12 significant digits and two error cells.
`excel/tests/docs.test.ts` runs it and compares the output with this block.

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
```

The source:

```ts
import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/roots.js";
import type { Fn, Root } from "../../wasm/js/roots.d.ts";
import { call, engine, setEngine } from "../src/engine.ts";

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
```
