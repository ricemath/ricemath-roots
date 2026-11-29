//! Chandrupatla's method: a hybrid of inverse quadratic interpolation and bisection without
//! derivatives.
//!
//! Status: planned. Row `ROOTS-CHANDRUPATLA-SOLVER` writes this module,
//! its test file `tests/chandrupatla.rs` and its spec file(s) in `spec/`. Nothing else is in this
//! file yet.
//!
//! Signature to write:
//!
//! ```text
//! pub fn chandrupatla<T: Float, F: FnMut(T) -> T>(f: F, a: T, b: T, options: &Options<T>) -> Result<Root<T>, Error<T>>
//! ```
//!
//! Citations:
//!
//! - Chandrupatla, T. R. (1997), A new hybrid quadratic/bisection algorithm for finding the zero
//!   of a nonlinear function without using derivatives, Advances in Engineering Software 28(3),
//!   145-149, doi 10.1016/s0965-9978(96)00051-8 (read: via scipy, the references of
//!   scipy/optimize/_chandrupatla.py, scipy 1.16.3; the paper was not read).
//!
//! Evaluation bound in the test: at most 3 times the bisection bound per problem; fewer
//! evaluations than bisection in total over the fixture rows.
