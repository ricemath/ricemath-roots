I will clear the JavaScript type-check findings in wasm/js/roots.js with JSDoc annotations.
I will preserve public signatures, arithmetic, and runtime behavior.
I will inspect the lint configuration, run focused JavaScript checks, and run tools/gate.sh.
I will record verification results and any environment limits here.
Initial tsc check could not run: TypeScript is absent and npm's offline cache has no compiler; wasm32 target is absent too. Added JSDoc for callbacks, frames, ABI exports and solver helpers, preserving executable expressions. No roots.js entry exists in the Rust exception baseline. Node syntax and lint-standard checks pass.
