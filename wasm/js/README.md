# @ricemath/roots

Bracketed scalar root finders (bisect, Brent, TOMS 748, Chandrupatla, ITP, Ridders, Newton, Halley) for
JavaScript. The package holds the `ricemath-roots` WebAssembly module and a thin wrapper; all computation
is in the module, so results are bit-identical with the Rust crate.

```sh
npm install @ricemath/roots
```

Node 22 or later:

```js
import { load, RootsError } from '@ricemath/roots';

const roots = await load(); // loads the packaged roots.wasm
const r = roots.f64.brent(x => x * x * x - 2 * x - 5, 2, 3);
console.log(r.root, r.evaluations, r.stop);
try {
  roots.f64.bisect(x => x * x + 1, -1, 1);
} catch (error) {
  if (error instanceof RootsError) console.log(error.code);
}
```

`load(bytes)` with module bytes or a compiled `WebAssembly.Module` still works. In a browser, `load()`
fetches `roots.wasm` next to `roots.js`.

Documentation: [docs/wasm.md](https://github.com/ricemath/ricemath-roots-rust/blob/main/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
