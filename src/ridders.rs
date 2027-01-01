//! Ridders' method: the midpoint and an exponential correction, two evaluations per iteration.
//!
//! Float type (D45): the solver computes in the caller's float type `T` (`f32` or `f64`); it does not
//! promote to f64.
//!
//! The specification is in `spec/ridders.yaml` and the tests are in
//! `tests/ridders.rs`.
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
//!   `scipy.optimize.ridder` in `scipy/optimize/_zeros_py.py`, scipy 1.16.3; the paper was not
//!   read).
//!
//! Evaluation bound in the test: at most 2 times the bisection bound per problem.

use crate::float::{Float, max as mx};
use crate::options::Options;
use crate::outcome::{Error, Root, Start, Stop, eval, start};

/// Finds a root in a sign-changing bracket by Ridders' exponential-fit method.
///
/// The ends may be in either order. Each iteration evaluates the midpoint, then a
/// correction if it is representable inside the retained half bracket. Scaling the
/// function values avoids overflow in the fit; a degenerate fit uses only bisection.
/// The returned estimate is the bracket end with the smaller absolute function value.
/// There are two initial evaluations and at most two per iteration. Every iteration
/// at least halves the bracket, apart from rounding.
///
/// # Usage
///
/// Use this for an exponential fit without derivatives; choose [`crate::bisect()`] for halving.
/// Use a continuous `f` with finite values and finite ends `a`, `b` in either order.
/// The end values must have opposite signs or include a zero; a pole is not a root.
/// Ends and `options.xtol` use the units of `x`; `rtol` is dimensionless.
/// Tolerances must be finite and nonnegative, and `max_iter` at least 1.
/// Equal ends succeed only at a zero; zero tolerances may stop at adjacent floats.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid options or nonfinite bracket ends,
/// [`Error::NoSignChange`] for nonzero end values of the same sign,
/// [`Error::NonFiniteValue`] for a nonfinite function value, and
/// [`Error::IterationLimit`] when the iteration budget is exhausted.
/// With default options, `f(x) = x - 1` on `[-MAX, MAX]` returns
/// [`Error::IterationLimit`].
///
/// # Examples
///
/// ```
/// use ricemath_roots::{Options, ridders};
/// let options = Options::<f64>::default();
/// let r = ridders(|x| x * x - 2.0, 0.0, 2.0, &options).unwrap();
/// assert!((r.root - core::f64::consts::SQRT_2).abs() <= options.tolerance(r.root));
/// ```
///
/// # How it fits
///
/// Use [`crate::bisect()`] or [`crate::brent()`] as alternatives. The method is [Ridders'
/// method](https://en.wikipedia.org/wiki/Ridders%27_method).
///
/// # See also
///
/// [`crate::bisect()`] uses one evaluation per iteration; [`crate::brent()`] uses interpolation.
///
/// # References
///
/// ```text
/// - Ridders (1979), A new algorithm for computing a single root of a real continuous function (not read; taken from SciPy 1.16.3 (BSD-3-Clause), scipy.optimize; see-also)
/// - Method: docs/methods/ridders.md#ridders
/// - Note: The paper was not read; the spec says it was taken from the references of scipy.optimize.ridder. The publication data were checked in the Crossref register on 2026-12-25. The formula is derived in full in the method page (exponential factor, then false position).
/// ```
pub fn ridders<T: Float, F: FnMut(T) -> T>(
    mut f: F,
    a: T,
    b: T,
    options: &Options<T>,
) -> Result<Root<T>, Error<T>> {
    let mut evaluations = 0;
    let (mut lo, mut hi, mut f_lo, mut f_hi) = match start(&mut f, a, b, options, &mut evaluations)?
    {
        Start::Done(root) => return Ok(root),
        Start::Bracket { lo, hi, f_lo, f_hi } => (lo, hi, f_lo, f_hi),
    };
    let mut iterations = 0;
    loop {
        let (best, value) = if f_lo.abs() <= f_hi.abs() {
            (lo, f_lo)
        } else {
            (hi, f_hi)
        };
        let result = |root, value, stop| Root {
            root,
            value,
            bracket: (lo, hi),
            iterations,
            evaluations,
            stop,
        };
        if options.converged(lo, hi, best) {
            return Ok(result(best, value, Stop::Tolerance));
        }
        let mid = crate::float::midpoint(lo, hi);
        if !(lo < mid && mid < hi) {
            return Ok(result(best, value, Stop::NoProgress));
        }
        if iterations == options.max_iter {
            return Err(Error::IterationLimit {
                best,
                bracket: (lo, hi),
                iterations,
                evaluations,
            });
        }
        iterations += 1;
        let fm = eval(&mut f, mid, &mut evaluations)?;
        if fm == T::ZERO {
            return Ok(Root {
                root: mid,
                value: fm,
                bracket: (lo, hi),
                iterations,
                evaluations,
                stop: Stop::ExactZero,
            });
        }

        let (candidate, denominator) = correction(lo, mid, f_lo, f_hi, fm);

        // Retain the midpoint half first, so even an unusable correction makes
        // progress. A valid Ridders correction lies in this half.
        if crate::float::opposite_signs(f_lo, fm) {
            hi = mid;
            f_hi = fm;
        } else {
            lo = mid;
            f_lo = fm;
        }
        if denominator == T::ZERO || !(lo < candidate && candidate < hi) {
            continue;
        }
        let fc = eval(&mut f, candidate, &mut evaluations)?;
        if fc == T::ZERO {
            return Ok(Root {
                root: candidate,
                value: fc,
                bracket: (lo, hi),
                iterations,
                evaluations,
                stop: Stop::ExactZero,
            });
        }
        if crate::float::opposite_signs(f_lo, fc) {
            hi = candidate;
            f_hi = fc;
        } else {
            lo = candidate;
            f_lo = fc;
        }
    }
}

fn correction<T: Float>(lo: T, mid: T, f_lo: T, f_hi: T, fm: T) -> (T, T) {
    // Normalize before forming fm^2 - f_lo*f_hi. Opposite endpoint signs
    // make this a sum of nonnegative terms; if both underflow, bisect.
    let scale = mx(mx(fm.abs(), f_lo.abs()), f_hi.abs());
    let u = fm / scale;
    let v = f_lo / scale;
    let w = f_hi / scale;
    let denominator = (u * u - v * w).sqrt();
    let direction = if f_lo > f_hi { T::ONE } else { -T::ONE };
    let candidate = mid + (mid - lo) * (direction * (u / denominator));
    (candidate, denominator)
}

#[rustfmt::skip]
#[path = "generated/ridders.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::correction;

    #[test]
    fn equal_endpoint_values_step_toward_lo() {
        // Given f(lo) = f(hi) = 0 on [0, 2] with mid 1 and f(mid) = 1, the scaled
        // denominator is sqrt(1 - 0) = 1 and the direction is -1 (f_lo is not greater
        // than f_hi), so the candidate is 1 + 1 * (-1 * 1) = 0 exactly.
        let (candidate, denominator) = correction(0.0_f64, 1.0, 0.0, 0.0, 1.0);
        assert_eq!(denominator.to_bits(), 1.0_f64.to_bits());
        assert_eq!(candidate.to_bits(), 0.0_f64.to_bits());
    }

    #[test]
    fn greater_lo_value_steps_toward_hi() {
        // Given f(lo) = 1 > f(hi) = -1 with f(mid) = 1, the direction is +1 and
        // the denominator is sqrt(1 + 1), so the candidate is 1 + 1/sqrt(2) > mid.
        let (candidate, denominator) = correction(0.0_f64, 1.0, 1.0, -1.0, 1.0);
        // 1 < sqrt(2) < 1.5, and 1 + 1/sqrt(2) lies in (1, 2).
        assert!(denominator > 1.0 && denominator < 1.5);
        assert!(candidate > 1.0 && candidate < 2.0);
    }
}
