//! The ITP method (interpolate, truncate, project): regula falsi with a truncation and a
//! projection that keeps the worst case of bisection.
//!
//! Status: planned. Row `ROOTS-ITP-SOLVER` writes this module,
//! its test file `tests/itp.rs` and its spec file(s) in `spec/`. Nothing else is in this
//! file yet.
//!
//! Signature to write:
//!
//! ```text
//! pub fn itp<T: Float, F: FnMut(T) -> T>(f: F, a: T, b: T, options: &Options<T>) -> Result<Root<T>, Error<T>>
//! ```
//!
//! Citations:
//!
//! - Oliveira, I. F. D. and Takahashi, R. H. C. (2020), ACM Trans. Math. Softw. (title, volume
//!   and doi: missing; read: via the ricemath plan, the paper was not read).
//! - Parameters fixed in this crate: kappa1 = 0.2 / (b - a) of the start bracket, kappa2 = 2,
//!   n0 = 1; epsilon = xtol / 2 (so n_half = ceil(log2((b - a) / xtol))), or EPSILON * max(|a|,
//!   |b|) / 2 when xtol is 0. The run stops with the rule of `Options`.
//!
//! Evaluation bound in the test: at most the bisection bound plus 1 per problem (the minmax
//! property with n0 = 1).
