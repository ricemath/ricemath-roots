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
`(i32, f64, i32)`, no result. It receives handle, x, and three NaN-initialized f64
slots (value, first derivative, second derivative); f32 rounds these outputs.
Methods 0..7: bisect, Brent, TOMS 748, Chandrupatla, ITP, Ridders, Newton, Halley.
Only 6/7 use x0. Status 100 means `unknown_method` without calling the host.
Other statuses/layouts match capi. Result buffers change only on status 0/4;
bracket buffers only on 0. Pointers are u32 addresses; strings are nul terminated.
One instance serves one thread. Nested calls use local results copied at the end.
Copy shared results before another successful call. Rust panics trap and reach
JavaScript as `WebAssembly.RuntimeError`.
