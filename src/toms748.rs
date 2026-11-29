//! Algorithm 748 of Alefeld, Potra and Shi: enclosing zeros with cubic inverse interpolation
//! and double-length secant steps.
//!
//! Status: planned. Row `ROOTS-TOMS-748-SOLVER` writes this module,
//! its test file `tests/toms748.rs` and its spec file(s) in `spec/`. Nothing else is in this
//! file yet.
//!
//! Signature to write:
//!
//! ```text
//! pub fn toms748<T: Float, F: FnMut(T) -> T>(f: F, a: T, b: T, options: &Options<T>) -> Result<Root<T>, Error<T>>
//! ```
//!
//! Citations:
//!
//! - Alefeld, G. E., Potra, F. A. and Shi, Y. (1995), Algorithm 748: Enclosing Zeros of
//!   Continuous Functions, ACM Trans. Math. Softw. 21(3), doi 10.1145/210089.210111 (read: via
//!   scipy, the source list of scipy/optimize/_tstutils.py, scipy 1.16.3; the paper was not
//!   read).
//! - The ACM TOMS Fortran code of algorithm 748 is under the ACM licence: do not read or copy it.
//!   Write the method from the description of the paper.
//!
//! Evaluation bound in the test: at most 3 times the bisection bound per problem; fewer
//! evaluations than bisection in total over the fixture rows.
