//! Brent's method: bracketing with inverse quadratic interpolation, the secant step and bisection.
//!
//! Status: planned. Row `ROOTS-BRENT-SOLVER` writes this module,
//! its test file `tests/brent.rs` and its spec file(s) in `spec/`. Nothing else is in this
//! file yet.
//!
//! Signature to write:
//!
//! ```text
//! pub fn brent<T: Float, F: FnMut(T) -> T>(f: F, a: T, b: T, options: &Options<T>) -> Result<Root<T>, Error<T>>
//! ```
//!
//! Citations:
//!
//! - Brent, R. P. (1973), Algorithms for Minimization Without Derivatives, Prentice-Hall, ch. 3-4
//!   (read: via scipy, the references of `scipy.optimize.brentq` in scipy/optimize/_zeros_py.py,
//!   scipy 1.16.3; the book was not read).
//! - Behaviour reference: `scipy.optimize.brentq` (BSD-3-Clause): the same termination rule and
//!   defaults. Not a text to translate.
//!
//! Evaluation bound in the test: at most 3 times the bisection bound per problem; fewer
//! evaluations than bisection in total over the fixture rows.
