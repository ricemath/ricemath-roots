# WebAssembly
The unpublished `ricemath-roots-wasm` member forwards a plain C ABI through [capi](c-api.md), without wasm-bindgen.

## Status

| Part | Work | Status |
|---|---|---|
| 1 | Crate, host callback, f64/f32 exports | done |
| 2 | JavaScript wrapper and handle table | done |
| 3 | Gate smoke test and types check | done |
| 4 | Problem catalog replay with equal bits | done |
| 5 | Complete documentation and example | pending |

With `wasm32-unknown-unknown` installed, build and inspect imports:
```sh
cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-roots-wasm
node -e 'const fs = require("node:fs"); const m = new WebAssembly.Module(fs.readFileSync("target/wasm32-unknown-unknown/release/ricemath_roots_wasm.wasm")); console.log(WebAssembly.Module.imports(m));'
```
## Module ABI

Exactly one import is required: `env.rm_roots_host`, kind `function`, parameters `(i32, f64, i32)`, no result.
It receives handle, x, and three NaN-initialized f64 slots: value, first derivative, second derivative. f32 rounds these outputs.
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
(frozen numeric ABI statuses), `RootsError`, and `load(source)`. Supply an
`ArrayBuffer`, typed array, or compiled `WebAssembly.Module`; `load` returns
`{ version, exports, f64, f32 }`. The raw instance exports are available for expert use.
The private `@ricemath/roots` package includes declarations in `roots.d.ts`; callers
supply the module bytes themselves.

Both precisions provide `defaults`, `bisect`, `brent`, `toms748`, `chandrupatla`,
`itp`, `ridders`, `newton`, `halley`, and `expandBracket`. Solvers take `(f, a, b,
options?)`; Newton and Halley insert `x0` before options and require callbacks
returning `[value, d1]` and `[value, d1, d2]`, respectively. Missing `xtol`, `rtol`,
and `maxIter` fields use `defaults()`. f32 arguments and callback outputs round to f32.
`maxIter` and `maxSteps` must be integers from 0 through 4294967295.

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

```js
import { load } from './wasm/js/roots.js';
// bytes is an ArrayBuffer or typed array supplied by the application.
const roots = await load(bytes);
const answer = roots.f64.brent(x => x * x - 2, 0, 2);
console.log(answer.root, answer.stop);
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
