//! Newton's and Halley's methods with a bracket safeguard.
//!
//! A step is refused and replaced by a bisection step when it leaves the open bracket, when
//! the derivative is 0 or not finite, or when the bracket did not shrink to half its width
//! over the last two iterations. The closure returns the value and the derivative(s); one
//! call is one evaluation.
//!
//! Status: planned. Row `ROOTS-NEWTON-AND-HALLEY-WITH-BRACKET-SAFEGUARD` writes this module,
//! its test file `tests/newton.rs` and its spec file(s) in `spec/`. Nothing else is in this
//! file yet.
//!
//! Signature to write:
//!
//! ```text
//! pub fn newton<T: Float, F: FnMut(T) -> (T, T)>(f: F, a: T, b: T, x0: T, options: &Options<T>) -> Result<Root<T>, Error<T>>
//! pub fn halley<T: Float, F: FnMut(T) -> (T, T, T)>(f: F, a: T, b: T, x0: T, options: &Options<T>) -> Result<Root<T>, Error<T>>
//! ```
//!
//! Citations:
//!
//! - Newton's method and Halley's method are classical; no source text is cited. Behaviour
//!   reference: `scipy.optimize.newton` (BSD-3-Clause, scipy/optimize/_zeros_py.py, scipy 1.16.3,
//!   read directly by the seed author): Halley's step there is the Newton step divided by 1 -
//!   (Newton step) * f'' / (2 f').
//!
//! Evaluation bound in the test: at most 2 times the bisection bound plus 1 per problem; fewer
//! evaluations than bisection in total over the rows with derivatives.
