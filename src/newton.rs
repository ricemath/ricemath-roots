//! Newton's and Halley's methods with a bracket safeguard.
//!
//! A step is refused and replaced by a bisection step when it leaves the open bracket, when
//! the derivative is 0 or not finite, or when the bracket did not shrink to half its width
//! over the last two iterations. The closure returns the value and the derivative(s); one
//! call is one evaluation.
//!
//! Status: implemented. Row `ROOTS-NEWTON-AND-HALLEY-WITH-BRACKET-SAFEGUARD`.
//! Tests: `tests/newton.rs`; specifications: `spec/newton.yaml` and `spec/halley.yaml`.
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
//!   reference: `scipy.optimize.newton` (BSD-3-Clause, scipy/optimize/_`zeros_py.py`, scipy 1.16.3,
//!   read directly by the seed author): Halley's step there is the Newton step divided by 1 -
//!   (Newton step) * f'' / (2 f').
//!
//! Evaluation bound in the test: at most 2 times the bisection bound plus 1 per problem; fewer
//! evaluations than bisection in total over the rows with derivatives.

#![expect(
    clippy::too_many_lines,
    reason = "lint standard v1 baseline: refactory clears it"
)]
use crate::float::Float;
use crate::options::Options;
use crate::outcome::{Error, Root, Start, Stop, eval, start};

/// Finds a root by Newton steps, retaining a bracket and bisecting refused steps.
///
/// Each iteration calls `f` once. `x0` must be finite and inside the closed bracket.
/// Zero or nonfinite derivatives cause bisection, rather than an error.
///
/// # Errors
/// Returns [`Error`] for invalid inputs, a missing sign change, nonfinite function
/// values, or an exhausted iteration limit.
/// For `f(x) = x - 0.3` on `[0, 1]` with `x0 = 0`, `max_iter = 1`
/// returns [`Error::IterationLimit`] with otherwise default options.
pub fn newton<T: Float, F: FnMut(T) -> (T, T)>(
    mut f: F,
    a: T,
    b: T,
    x0: T,
    options: &Options<T>,
) -> Result<Root<T>, Error<T>> {
    solve(
        |x| {
            let (value, derivative) = f(x);
            (value, derivative, T::ZERO)
        },
        a,
        b,
        x0,
        options,
    )
}

/// Finds a root by Halley steps, retaining a bracket and bisecting refused steps.
///
/// Each iteration calls `f` once. `x0` must be finite and inside the closed bracket.
/// Zero or nonfinite derivatives, and nonfinite steps, cause bisection.
///
/// # Errors
/// Returns [`Error`] for invalid inputs, a missing sign change, nonfinite function
/// values, or an exhausted iteration limit.
/// For `f(x) = x - 0.3` on `[0, 1]` with `x0 = 0`, `max_iter = 1`
/// returns [`Error::IterationLimit`] with otherwise default options.
pub fn halley<T: Float, F: FnMut(T) -> (T, T, T)>(
    f: F,
    a: T,
    b: T,
    x0: T,
    options: &Options<T>,
) -> Result<Root<T>, Error<T>> {
    solve(f, a, b, x0, options)
}

fn solve<T: Float, F: FnMut(T) -> (T, T, T)>(
    mut f: F,
    a: T,
    b: T,
    x0: T,
    options: &Options<T>,
) -> Result<Root<T>, Error<T>> {
    if !x0.is_finite() || x0 < a.min(b) || x0 > a.max(b) {
        return Err(Error::InvalidInput {
            reason: "x0 must be finite and inside the bracket",
        });
    }
    let mut value = |x| f(x).0;
    let mut evaluations = 0;
    let (mut lo, mut hi, mut f_lo, mut f_hi) =
        match start(&mut value, a, b, options, &mut evaluations)? {
            Start::Done(root) => return Ok(root),
            Start::Bracket { lo, hi, f_lo, f_hi } => (lo, hi, f_lo, f_hi),
        };
    let mut iterations = 0;
    let mut candidate = x0;
    // Half widths avoid overflow even when the bracket spans both finite extremes.
    let halfwidth = |lo: T, hi: T| hi * T::HALF - lo * T::HALF;
    let mut previous = halfwidth(lo, hi);
    let mut two_ago = previous;
    loop {
        let (best, f_best) = if f_lo.abs() <= f_hi.abs() {
            (lo, f_lo)
        } else {
            (hi, f_hi)
        };
        let root = |stop| Root {
            root: best,
            value: f_best,
            bracket: (lo, hi),
            iterations,
            evaluations,
            stop,
        };
        if options.converged(lo, hi, best) {
            return Ok(root(Stop::Tolerance));
        }
        let midpoint = T::midpoint(lo, hi);
        if !(lo < midpoint && midpoint < hi) {
            return Ok(root(Stop::NoProgress));
        }
        if iterations == options.max_iter {
            return Err(Error::IterationLimit {
                best,
                bracket: (lo, hi),
                iterations,
                evaluations,
            });
        }
        let width = halfwidth(lo, hi);
        if !candidate.is_finite()
            || (iterations > 0 && !(lo < candidate && candidate < hi))
            || (iterations >= 2 && width > two_ago * T::HALF)
        {
            candidate = midpoint;
        }
        // Keep derivatives from the same call that the shared helper counts and validates.
        let mut derivatives = (T::ZERO, T::ZERO);
        let mut value = |x| {
            let (fx, d1, d2) = f(x);
            derivatives = (d1, d2);
            fx
        };
        iterations += 1;
        let fx = eval(&mut value, candidate, &mut evaluations)?;
        if fx == T::ZERO {
            return Ok(Root {
                root: candidate,
                value: fx,
                bracket: (lo, hi),
                iterations,
                evaluations,
                stop: Stop::ExactZero,
            });
        }
        if T::opposite_signs(f_lo, fx) {
            hi = candidate;
            f_hi = fx;
        } else {
            lo = candidate;
            f_lo = fx;
        }
        let (d1, d2) = derivatives;
        let step = fx / d1;
        let correction = T::ONE - (step * T::HALF) * (d2 / d1);
        candidate = if d1 == T::ZERO || !d1.is_finite() || !d2.is_finite() {
            T::NAN
        } else {
            candidate - step / correction
        };
        two_ago = previous;
        previous = width;
    }
}
