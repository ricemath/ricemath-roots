# WebAssembly
The unpublished `ricemath-roots-wasm` member forwards a plain C ABI through [capi](c-api.md), without wasm-bindgen.

## Status

| Part | Work | Status |
|---|---|---|
| 1 | Crate, host callback, f64/f32 exports | done |
| 2 | JavaScript wrapper and handle table | done |
| 3 | Gate smoke test and types check | done |
| 4 | Problem catalog replay with equal bits | done |
| 5 | Complete documentation and example | done |

## Install from npm

```sh
npm install @ricemath/roots
```

Use Node 22 or later. The npm page is https://www.npmjs.com/package/@ricemath/roots.

## Build

Run from the repository root. Installing the target is an owner step; the gate
checks for it but does not install it:

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown -p ricemath-roots-wasm
```

The output is `target/wasm32-unknown-unknown/release/ricemath_roots_wasm.wasm`.
The module needs no wasm-bindgen, wasm-pack, or npm. The gate builds offline and
copies the default module to `target/wasm/ricemath_roots_wasm.wasm` for its checks.

## Module ABI

Exactly one import is required: `env.rm_roots_host`, kind `function`, parameters `(i32, f64, i32)`, no result.
It receives handle, x, and three NaN-initialized f64 slots: value, first derivative, second derivative. f32 rounds these outputs.
The module exports the 9 functions of the crate: `rm_roots_wasm_solve` (and `_f32`) runs one of the 8 solvers
by method index, and `rm_roots_wasm_expand` (and `_f32`) runs `expand_bracket`.
Methods 0..7: bisect, Brent, TOMS 748, Chandrupatla, ITP, Ridders, Newton, Halley. Only 6/7 use x0.
Status 100 means `unknown_method` without calling the host. Other statuses/layouts match capi.
Result buffers change only on status 0/4; bracket buffers only on 0. Pointers are u32 addresses; strings are nul terminated.
The four result floats are `root`, `value`, `lo`, `hi`; bracket floats are
`lo`, `hi`, `fLo`, `fHi`. Offsets below are bytes from the corresponding pointer:

| Fields | f64 offsets | f32 offsets | Type |
|---|---|---|---|
| Four floats | 0, 8, 16, 24 | 0, 4, 8, 12 | f64 or f32 |
| Result iterations, evaluations | 32, 36 | 16, 20 | u32 |
| Result stop | 40 | 24 | i32 |
| Bracket evaluations | 32 | 16 | u32 |

One instance serves one thread. Nested calls use local results copied at the end. Copy shared results before another successful call.
Rust panics trap and reach JavaScript as `WebAssembly.RuntimeError`.


## JavaScript wrapper

`wasm/js/roots.js` is an ES module for Node 22 and browsers. It exports `STATUS`
(frozen numeric ABI statuses), `RootsError`, and `load(source, options?)`. Supply an
`ArrayBuffer`, typed array, or compiled `WebAssembly.Module`; `load` returns
`{ version, exports, f64, f32 }`. The raw instance exports are available for expert use.
The `@ricemath/roots` package includes declarations in `roots.d.ts`. It also ships
`roots.wasm`, so `load()` needs no argument. See [wasm/js/README.md](../wasm/js/README.md).

Both precisions provide `defaults`, `bisect`, `brent`, `toms748`, `chandrupatla`,
`itp`, `ridders`, `newton`, `halley`, and `expandBracket` (the crate's `expand_bracket`). Solvers take `(f, a, b,
options?)`; Newton and Halley insert `x0` before options and require callbacks
returning `[value, d1]` and `[value, d1, d2]`, respectively. Missing `xtol`, `rtol`,
and `maxIter` fields use `defaults()`. f32 arguments and callback outputs round to f32.
`maxIter` and `maxSteps` must be integers from 0 through 4294967295.

The object that `load` returns also has `solveSystem`, `solveSystemWithJacobian`, `systemWorkLen` and `systemDefaults`. They solve n equations in n unknowns (n from 1 to 50), in double precision only. An exception in your callback ends the run and comes out of the call after the module call has returned. Inputs, results and errors are in [wasm/js/README.md](../wasm/js/README.md). `wasm/tests/system.mjs` replays the reference file `tests/systems_data/systems.tsv` and tests invalid input.

A solver returns `{ root, value, lo, hi, iterations, evaluations, stop }`, where
`stop` is `none`, `exact_zero`, `tolerance`, or `no_progress`.
`expandBracket(f, a, b, factor, maxSteps)` returns `{ lo, hi, fLo, fHi, evaluations }`.
Failures throw `RootsError` with numeric `status`, ABI name `code`, and message
`<code> (status <status>)`. Only iteration limit (4) carries a root in `partial`;
other statuses set it to null. WebAssembly traps propagate as runtime errors.

Each call registers its callback under a fresh handle in a Map, deleting it in
`finally`. Nested calls have their own handles and error state. The host writes
number or array results into three f64 slots, obtaining a fresh memory view on
each callback because memory can grow. It saves the first thrown value and writes
NaN rather than throwing through WebAssembly frames, which would leave the module
stack pointer unrestored. After the export returns, the wrapper rethrows that
same value. Result objects copy the shared buffers before another call can change them.

## All roots of a polynomial

The object that `load` returns has five more functions, in double precision only. They find the real and complex roots of a polynomial with real coefficients. They take no callback, so no error or exception crosses the WebAssembly call from your code.

The plain call comes first: `roots.quadraticRoots(a, b, c)` and `roots.cubicRoots(a, b, c, d)` take the usual names (`a` is the leading coefficient and is not 0). They return `{ re, im }`, two arrays with the real and the imaginary parts of the roots. `roots.polynomialRoots(coefficients, options?)` takes the coefficients with the constant term first (ascending powers), 2 to 129 numbers, all finite, the last one not 0. It returns `{ re, im, sweeps }` with one entry per root. Only `options.maxIter` is read. `roots.polynomialRootErrors(coefficients, re, im)` returns an array with, for each root, a bound for the distance to the nearest true root. `roots.polynomialRootsWorkLen(degree)` returns `3 * (degree + 1)`, the length of the work memory that the module uses; you do not need it. Units: a root has the unit of `x`.

Errors: invalid input (a value that is not finite, `a = 0`, a wrong length) throws `RootsError` with the code `invalid_input`. A root that does not stop within `maxIter` sweeps throws `RootsError` with the code `iteration_limit`. The example is in the [Example](#example) section: the gate runs it and compares the printed lines. `wasm/tests/polynomial.mjs` replays the common reference rows of the Rust tests with the tolerance of the Rust test and tests invalid input.

## Count and find the real roots of an integer polynomial

The object that `load` returns has 12 more functions. They count and find the real roots of a polynomial with integer coefficients exactly (the Rust module `sturm`). The coefficients are an array, constant term first, at most 31 of them (degree 30). Each integer is a `BigInt` or a safe integer `number`; any other value (a fraction, a string, a number above 2^53, a value outside 64 bits) throws `RootsError` with the code `invalid_input`. They take no callback, so no error or exception crosses the WebAssembly call.

The plain call comes first: `roots.countRealRoots([-6, 11, -6, 1])` gives `3`, the number of distinct real roots of `x^3 - 6x^2 + 11x - 6`. `countPositiveRoots(c)`, `countNegativeRoots(c)` and `signChanges(c)` take the same array. `countRealRootsIn(c, aNum, aDen, bNum, bDen)` counts the roots in `(a, b]` with `a = aNum / aDen` and `b = bNum / bDen`. `countRealRootsRational(num, den)` and `countRealRootsInRational(num, den, ...)` take the coefficients `num[i] / den[i]`. `hasMultipleRoot(c)` gives `true` or `false`. `rootBound(c)` gives `B` with `|x| < B` for each root. `isolateRealRoots(c)` gives `[{ lo, hi }]`, one interval `(lo, hi]` for each root, rising. `refineRealRoots(c, intervals, tolerance = 0)` and `realRoots(c)` give `[{ root, width }]`; units are the unit of `x`.

Errors: `RootsError` with the code `invalid_input` for an empty or zero polynomial, more than 31 coefficients, `a >= b`, a zero denominator, a negative tolerance or an interval with no sign change. The code `overflow` (status 8, `STATUS.OVERFLOW`) means that a 128-bit step of the exact arithmetic overflowed; no wrong number is given. `sturm_sequence` and `square_free_part` are not offered: their results are 128-bit integers, which the module does not pass. The example is in the [Example](#example) section (the line `real_roots`). `wasm/tests/sturm.mjs` replays `tests/fixtures_sturm/sturm.tsv` with the rules of `tests/sturm.rs` and tests invalid input.

## Use from Node

Load the module bytes with Node's standard library. Run this ES module from the
repository root after the build above:

```js
import { readFileSync } from 'node:fs';
import { load } from './wasm/js/roots.js';

const roots = await load(readFileSync(
  'target/wasm32-unknown-unknown/release/ricemath_roots_wasm.wasm',
));
const answer = roots.f64.brent(x => x * x - 2, 0, 2);
console.log(answer.root, answer.stop);
```

## Rules

One instance is for one thread. A nested call from a callback is permitted;
results are copied into separate JavaScript objects before returning. An exception
from a callback is thrown again after the solver call returns. A Rust panic is a
`WebAssembly.RuntimeError` (a trap).

The npm package `@ricemath/roots` (see `wasm/js/package.json`) ships `roots.wasm`
next to `roots.js`. Call `load()` with no argument to use it. To use the wrapper
from this repository, import it by its path and supply the module bytes.
A browser example page is not made yet.

## Example

The complete ES module is [wasm/js/example.mjs](../wasm/js/example.mjs).
It solves `x*x*x - 2*x - 5` on `[2, 3]` with Brent (f64) and ITP (f32), then
`x*x - 2` on `[0, 2]` with Newton, derivative `2*x` and `x0 = 1`.
The last call catches `RootsError` for `x*x + 1` on `[-1, 1]` and prints its
status and code. It then finds the roots of `x^2 - 3x + 2` with `quadraticRoots` and the roots of `x^2 + 2x + 5` with `polynomialRoots`. The callbacks use JavaScript arithmetic only.

After the gate has copied the default module, run:

```sh
node wasm/js/example.mjs target/wasm/ricemath_roots_wasm.wasm
```

The gate compares the output with this block:

<!-- expected output of wasm/js/example.mjs -->
```text
brent: root=2.09455148154275 evaluations=19 stop=tolerance
itp_f32: root=2.09455 evaluations=8 stop=tolerance
newton: root=1.41421356237309 evaluations=38 stop=tolerance
bisect: status=1 code=no_sign_change
quadratic: re=1 2 im=0 0
polynomial: re=-1.000000 -1.000000 im=2.000000 -2.000000
real_roots: count=3 roots=1.000000 2.000000 3.000000
```

## Tests

Run `nice -n 10 tools/gate.sh`. Its step
`WebAssembly: module builds; wrapper smoke test and types check under Node`
builds the release module offline, then runs both scripts below. If Node or
`wasm32-unknown-unknown` is missing, it prints a `SKIPPED` line and continues.

`node tools/wasm-replay/check-types.mjs target/wasm/ricemath_roots_wasm.wasm`
compares wrapper exports and declaration names, including the members of both
solver objects and the loaded root object. It also checks private package metadata.

`node tools/wasm-replay/smoke.mjs target/wasm/ricemath_roots_wasm.wasm`
checks the sole host import, all solvers in both precisions, evaluation counts,
expansion, errors, repeated callback exceptions, nested calls, and crate version.

The step `WebAssembly: example of docs/wasm.md, output as in the document`
runs `wasm/js/example.mjs` against the default module and compares stdout exactly
with the expected block above. It fails if the block is empty or the output
differs. It has the same Node and target prerequisites as the other WebAssembly
steps and prints `SKIPPED` when either is missing.

## Proof of equal bits

JavaScript `Math.sin`, `Math.exp`, and `Math.pow` cannot prove equal bits with
Rust `libm`. The optional `catalog` feature exports the repository's 204 problem
functions and derivatives compiled with `libm` into WebAssembly. The replay's
catalog callbacks call those exports through JavaScript, exercising the wrapper
and both solver precisions against direct core results from `catalog_results`.
A second callback uses pure JavaScript arithmetic, with the catalog's operation
order, for `f1`, `f2`, `f3`, `f4`, `f5`, `aps07`, `aps11`, `fun1`, `fun2`, `fun3`.
It covers bracketing solvers and expansion; derivative solvers use catalog callbacks.

The gate's catalog step compares every result float bit, status, iteration and
evaluation count, and stop code, including iteration-limit partial results and
f32 rounding. The reference stream includes every problem even when a call fails.
Missing records or methods and mismatches fail the replay, which reports at most
20 differences with problem id, method, precision, and callback kind.
The default module built by the preceding smoke step has no catalog exports.

A successful full run prints `wasm replay: 3484 catalog calls and 378 JavaScript
calls with equal bits (f64 and f32)`. Each precision runs six bracketing solvers
and expansion on all 204 problems, plus Newton and Halley on 157 problems with
both derivatives and a starting point. The arithmetic subset has 27 problems.

To run the replay directly after building with `--features catalog`:
```sh
cargo run --offline --locked -j 2 -p ricemath-roots-wasm --features catalog --example catalog_results | node tools/wasm-replay/replay.mjs target/wasm/ricemath_roots_wasm_catalog.wasm
```
The gate builds and copies that catalog module separately from the default module.

## SIMD128 selection and package size

The npm package keeps one normal `roots.wasm`. The SIMD128 pilot reached at most
1.122x for the two tested functions, below the required 1.2x. See the full
[measurements and decision](benchmarks.md#webassembly-simd128-pilot). No second
build is planned for the other libraries from this pilot.

To build both candidates offline, run `bash wasm/build-simd-pilot.sh`. This writes
normal and SIMD128 modules, with separate catalog modules, under `target/wasm/`.
The default normal module is 91,758 bytes; the SIMD128 candidate is 89,839 bytes.
Neither catalog module is included in the npm package. With the files in this
revision, `npm pack --offline --dry-run --json` reports 42,442 bytes compressed
and 151,894 bytes unpacked, including the module, wrapper, types, README and
licence notices (eight files).

For experiments, call `load(normalBytes, { simdSource: simdBytes })`. Sources accept
bytes or compiled `WebAssembly.Module` objects, without physical units. The returned
object and solver signatures are the same. The default `simd: 'auto'` uses
`WebAssembly.validate()` on a small SIMD128 module to select the candidate; a host
without SIMD128 uses the normal bytes. `simd: 'off'` forces the normal bytes.
`simd: 'on'` requires both a candidate and SIMD128 support. Missing candidate or
invalid mode throws `TypeError`; unsupported forced SIMD128 throws `Error`.
Compilation and instantiation errors propagate. No candidate is fetched by default.

Supported browser families are Chrome, Edge, Firefox and Safari when ES modules,
WebAssembly, BigInt and the standard typed-array APIs are enabled. The normal
package does not require SIMD128. Candidate selection depends on feature validation,
not a browser version or user-agent string. Browser execution was not measured in
this pilot; the automated runtime checks use Node 22.22.1.

The gate replays both catalog modules against native reference bits, then reads
all 397 generated fixture rows and compares 2,998 forced-build solver pairs. It
also checks selection with SIMD validation forced to fail, plus success, errors,
partial results and reversed brackets in both precisions. New Node tests take
less than one minute; performance measurements are a separate command.
