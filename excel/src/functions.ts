// The f64 side of the wasm wrapper has no member for attach_derivative: it takes a Dual number,
// and wasm/js/README.md lists it as "Not in this language". No custom function can bind it yet.

/** Public functions of the Rust crate that the wrapper does not export. */
export const MISSING_FROM_WRAPPER: readonly string[] = ["attach_derivative"];
