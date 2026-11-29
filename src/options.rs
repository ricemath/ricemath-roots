//! The options of every solver: tolerances and the iteration limit.

use crate::float::Float;
use crate::outcome::Error;

/// Tolerances and the iteration limit of a solver.
///
/// A bracketing solver stops with [`Stop::Tolerance`](crate::Stop::Tolerance) when its bracket
/// `[a, b]` and its current estimate `x` satisfy
///
/// ```text
/// |b - a| <= xtol + rtol * |x|
/// ```
///
/// This is the rule of `scipy.optimize.brentq` (its test compares half the bracket with half
/// the tolerance). Design point R3 of `PLAN.md`.
///
/// Defaults (the scipy defaults of `brentq`): `xtol = 2e-12`, `rtol = 4 * EPSILON` of the type,
/// `max_iter = 100`. Change a field after [`Options::default`]:
///
/// ```
/// let mut options = ricemath_roots::Options::<f64>::default();
/// options.xtol = 1e-14;
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Options<T> {
    /// Absolute tolerance on the width of the bracket. Finite and at least 0.
    pub xtol: T,
    /// Relative tolerance on the width of the bracket. Finite and at least 0.
    pub rtol: T,
    /// The largest number of iterations (an iteration evaluates the function once or a few
    /// times; each solver documents its count). At least 1.
    pub max_iter: u32,
}

impl<T: Float> Default for Options<T> {
    fn default() -> Self {
        Self {
            xtol: T::from_f64(2e-12),
            rtol: T::from_u32(4) * T::EPSILON,
            max_iter: 100,
        }
    }
}

impl<T: Float> Options<T> {
    /// The tolerance on the bracket width at the estimate `x`: `xtol + rtol * |x|`.
    #[inline]
    pub fn tolerance(&self, x: T) -> T {
        self.xtol + self.rtol * x.abs()
    }

    /// True when the bracket `[a, b]` (either order) meets the tolerance at `x`.
    #[inline]
    pub fn converged(&self, a: T, b: T, x: T) -> bool {
        (b - a).abs() <= self.tolerance(x)
    }

    /// Checks the fields: tolerances finite and at least 0, `max_iter` at least 1.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] naming the first field that is wrong.
    pub fn validate(&self) -> Result<(), Error<T>> {
        let ok = |v: T| v.is_finite() && v >= T::ZERO;
        if !ok(self.xtol) {
            return Err(Error::InvalidInput {
                reason: "xtol must be finite and at least 0",
            });
        }
        if !ok(self.rtol) {
            return Err(Error::InvalidInput {
                reason: "rtol must be finite and at least 0",
            });
        }
        if self.max_iter == 0 {
            return Err(Error::InvalidInput {
                reason: "max_iter must be at least 1",
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Options;
    use crate::outcome::Error;

    #[test]
    fn defaults_are_the_scipy_defaults() {
        let o = Options::<f64>::default();
        assert_eq!(o.xtol, 2e-12);
        assert_eq!(o.rtol, 4.0 * f64::EPSILON);
        assert_eq!(o.max_iter, 100);
        let o = Options::<f32>::default();
        assert_eq!(o.rtol, 4.0 * f32::EPSILON);
    }

    #[test]
    fn tolerance_rule() {
        let o = Options::<f64>::default();
        assert_eq!(o.tolerance(-2.0), 2e-12 + 8.0 * f64::EPSILON);
        assert!(o.converged(1.0, 1.0 + 1e-12, 1.0));
        assert!(!o.converged(1.0 + 3e-12, 1.0, 1.0));
    }

    #[test]
    fn validate_rejects_bad_fields() {
        let mut o = Options::<f64>::default();
        assert_eq!(o.validate(), Ok(()));
        o.xtol = f64::NAN;
        assert!(matches!(o.validate(), Err(Error::InvalidInput { .. })));
        o = Options::default();
        o.rtol = -1.0;
        assert!(matches!(o.validate(), Err(Error::InvalidInput { .. })));
        o = Options::default();
        o.max_iter = 0;
        assert!(matches!(o.validate(), Err(Error::InvalidInput { .. })));
    }
}
