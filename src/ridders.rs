//! Ridders' method: the midpoint and an exponential correction, two evaluations per iteration.
//!
//! Status: planned. Row `ROOTS-RIDDERS-SOLVER` writes this module,
//! its test file `tests/ridders.rs` and its spec file(s) in `spec/`. Nothing else is in this
//! file yet.
//!
//! Signature to write:
//!
//! ```text
//! pub fn ridders<T: Float, F: FnMut(T) -> T>(f: F, a: T, b: T, options: &Options<T>) -> Result<Root<T>, Error<T>>
//! ```
//!
//! Citations:
//!
//! - Ridders, C. F. J. (1979), A New Algorithm for Computing a Single Root of a Real Continuous
//!   Function, IEEE Trans. Circuits Systems 26, 979-980 (read: via scipy, the references of
//!   `scipy.optimize.ridder` in scipy/optimize/_zeros_py.py, scipy 1.16.3; the paper was not
//!   read).
//!
//! Evaluation bound in the test: at most 2 times the bisection bound per problem.
