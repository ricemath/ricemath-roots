# WebAssembly

The unpublished `ricemath-roots-wasm` member forwards a plain C ABI through
[capi](c-api.md), without wasm-bindgen.

| Part | Work | Status |
|---|---|---|
| 1 | Crate, host callback, f64/f32 exports | done |
| 2 | JavaScript wrapper and handle table | pending |
| 3 | Gate smoke test and types check | pending |
| 4 | Problem catalog replay with equal bits | pending |
| 5 | Complete documentation and example | pending |

With `wasm32-unknown-unknown` installed, build and inspect imports:

```sh
cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-roots-wasm
node -e 'const fs = require("node:fs"); const m = new WebAssembly.Module(fs.readFileSync("target/wasm32-unknown-unknown/release/ricemath_roots_wasm.wasm")); console.log(WebAssembly.Module.imports(m));'
```

Exactly one import is required: `env.rm_roots_host`, kind `function`, parameters
`(i32, f64, i32)`, no result. The host receives handle, x, and three f64 output
slots initialized to NaN (value, first derivative, second derivative). f32
callbacks compute in f64 and round outputs to f32. Methods 0..7 are bisection,
Brent, TOMS 748, Chandrupatla, ITP, Ridders, Newton, Halley; only 6/7 use x0.
Status 100 is `unknown_method`, without a callback. Other codes and layouts match
capi. Result buffers change only on status 0/4; bracket buffers only on status 0.
Pointer exports return u32 linear-memory addresses; strings are nul terminated.
Use one instance per thread. Nested callbacks are supported through local
results copied at completion. Copy shared results before the next successful
call. A Rust panic traps; JavaScript receives `WebAssembly.RuntimeError`.
