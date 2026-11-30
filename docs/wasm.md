# WebAssembly

The unpublished `ricemath-roots-wasm` workspace member provides a plain C ABI
through the functions of [capi](c-api.md), without wasm-bindgen.

| Part | Work | Status |
|---|---|---|
| 1 | Crate, host callback, f64/f32 exports | done |
| 2 | JavaScript wrapper and handle table | pending |
| 3 | Gate smoke test and types check | pending |
| 4 | Problem catalog replay with equal bits | pending |
| 5 | Complete documentation and example | pending |

Build with the installed `wasm32-unknown-unknown` target:

```sh
cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-roots-wasm
node -e 'const fs = require("node:fs"); const m = new WebAssembly.Module(fs.readFileSync("target/wasm32-unknown-unknown/release/ricemath_roots_wasm.wasm")); console.log(WebAssembly.Module.imports(m));'
```

The import list must contain exactly one entry: `env.rm_roots_host`, kind
`function`, with parameters `(i32, f64, i32)` and no result. It receives a u32
handle, x, and a pointer to three f64 values initialized to NaN. The host writes
the value and, as needed, first and second derivatives. f32 callbacks compute
in f64 and round each output to f32.

`rm_roots_wasm_solve` and `_solve_f32` select methods 0 through 7: bisection,
Brent, TOMS 748, Chandrupatla, ITP, Ridders, Newton, Halley. Only the last two use
x0. Status 100 means `unknown_method` and invokes no callback. Other status and
stop codes match the C API. Result buffers change only on status 0 or 4;
`rm_roots_wasm_expand` and `_expand_f32` change bracket buffers only on status 0.

The `_result_ptr`, `_result_ptr_f32`, `_bracket_ptr`, and `_bracket_ptr_f32`
exports return u32 linear-memory addresses. C result sizes are 48/28 bytes and
bracket sizes are 40/20 bytes for f64/f32. Result fields are root, value, lo, hi,
iterations, evaluations, stop (offsets 0,8,16,24,32,36,40 for f64 and
0,4,8,12,16,20,24 for f32). Bracket fields are lo, hi, f_lo, f_hi, evaluations
(offsets 0,8,16,24,32 and 0,4,8,12,16). Defaults, status names, and version are
available through the `rm_roots_wasm_default_*`, `_status_name`, and `_version`
exports. Strings are static and nul terminated.

Use one instance per thread. Callbacks may make nested calls: every operation
keeps its result local until it completes. Copy the shared result before the
next successful call. A Rust panic traps the WebAssembly instance;
`catch_unwind` cannot catch it, and JavaScript receives `WebAssembly.RuntimeError`.
