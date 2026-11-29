//! Interval expansion: widen an interval around its centre until the function changes sign.
//!
//! Each step multiplies the width by `factor` and keeps the centre:
//! `lo = c - factor * (c - lo)`, `hi = c + factor * (hi - c)`. One step is two evaluations.
//!
//! Status: planned. Row `ROOTS-BRACKET-EXPANSION` writes this module,
//! its test file `tests/bracket.rs` and its spec file(s) in `spec/`. Nothing else is in this
//! file yet.
//!
//! Signature to write:
//!
//! ```text
//! pub fn expand_bracket<T: Float, F: FnMut(T) -> T>(f: F, a: T, b: T, factor: T, max_steps: u32) -> Result<Bracket<T>, Error<T>>
//! ```
//!
//! Citations:
//!
//! - Behaviour reference: `scipy.optimize` `_bracket_root` (BSD-3-Clause,
//!   scipy/optimize/_bracket.py, scipy 1.16.3; its default growth factor is 2; read directly by
//!   the seed author, signature and parameter text only).
//!
//! Evaluation bound in the test: 2 + 2 * max_steps at most.
