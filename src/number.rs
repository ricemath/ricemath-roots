//! Exact input numbers for ratio forms, and one rounding for f32 and ratio forms.

use crate::Error;

pub use num_core::Fraction;

mod sealed {
    pub trait Sealed {}
}

/// A number accepted by exact ratio forms: `i32`, `u32`, `i64`, `u64`, a [`Fraction`],
/// or an `(i64, i64)` numerator and denominator pair. A call can mix these types.
/// Integers beyond the default literal range need an explicit type.
///
/// # Examples
///
/// ```
/// use ricemath_roots::{ExactNumber, Fraction};
/// assert_eq!((4, 6).to_fraction(), Fraction::new(2, 3));
/// assert_eq!(9_007_199_254_740_992_i64.to_f64(), Some(9_007_199_254_740_992.0));
/// assert_eq!(9_007_199_254_740_993_i64.to_f64(), None);
/// ```
pub trait ExactNumber: sealed::Sealed + Copy {
    /// Returns the exact value, or `None` for a zero denominator or overflow.
    fn to_fraction(self) -> Option<Fraction>;

    /// Returns an exactly representable integer or a once-rounded ratio as `f64`.
    fn to_f64(self) -> Option<f64> {
        self.to_fraction().and_then(Fraction::to_float::<f64>)
    }
}

macro_rules! integers {
    ($($t:ty),* $(,)?) => {$ (
        impl sealed::Sealed for $t {}
        impl ExactNumber for $t {
            fn to_fraction(self) -> Option<Fraction> {
                Some(Fraction::from_int(self.into()))
            }
            fn to_f64(self) -> Option<f64> {
                let size = i128::from(self).unsigned_abs();
                let bits = 128 - size.leading_zeros();
                (bits <= 53 + size.trailing_zeros()).then(|| Fraction::from_int(self.into()).to_float::<f64>()).flatten()
            }
        }
    )*};
}
integers!(i32, u32, i64, u64);

impl sealed::Sealed for Fraction {}
impl ExactNumber for Fraction {
    fn to_fraction(self) -> Option<Fraction> {
        Some(self)
    }
}

impl sealed::Sealed for (i64, i64) {}
impl ExactNumber for (i64, i64) {
    fn to_fraction(self) -> Option<Fraction> {
        Fraction::new(self.0.into(), self.1.into())
    }
}

/// Returns the input error for a number that cannot be represented as required.
pub(crate) fn refused(input: &'static str) -> Error<f64> {
    Error::InvalidInput {
        reason: match input {
            "work" => "work must have a place for each number of the lists",
            _ => "input must be exactly representable as f64 or have a nonzero denominator",
        },
    }
}

pub(crate) fn real<T: ExactNumber>(x: T, input: &'static str) -> Result<f64, Error<f64>> {
    x.to_f64().ok_or_else(|| refused(input))
}

pub(crate) fn ratio<T: ExactNumber>(x: T, input: &'static str) -> Result<Fraction, Error<f64>> {
    x.to_fraction().ok_or_else(|| refused(input))
}

pub(crate) fn whole<T: TryInto<i128>>(x: T) -> Option<Fraction> {
    x.try_into().ok().map(Fraction::from_int)
}

pub(crate) fn nearest(x: Fraction) -> f64 {
    x.to_float::<f64>().unwrap_or(f64::NAN)
}

pub(crate) fn exact(x: Option<Fraction>) -> Result<Fraction, Error<f64>> {
    x.ok_or(Error::InvalidInput {
        reason: "exact ratio calculation overflowed; use the plain form",
    })
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "this is the one rounding of an f32 form"
)]
pub(crate) const fn rounded(x: f64) -> f32 {
    x as f32
}

pub(crate) fn single(x: f64) -> Result<f32, Error<f64>> {
    let y = rounded(x);
    if y.is_finite() || !x.is_finite() {
        Ok(y)
    } else {
        Err(Error::InvalidInput {
            reason: "result is outside the range of f32",
        })
    }
}

type Parts<'a> = Result<(&'a mut [f64], &'a mut [f64]), Error<f64>>;

pub(crate) fn widen<'a>(from: &[f32], work: &'a mut [f64]) -> Parts<'a> {
    let (to, rest) = work
        .split_at_mut_checked(from.len())
        .ok_or_else(|| refused("work"))?;
    for (y, x) in to.iter_mut().zip(from) {
        *y = f64::from(*x);
    }
    Ok((to, rest))
}

pub(crate) fn fill<'a, T: ExactNumber>(
    from: &[T],
    work: &'a mut [f64],
    input: &'static str,
) -> Parts<'a> {
    let (to, rest) = work
        .split_at_mut_checked(from.len())
        .ok_or_else(|| refused("work"))?;
    for (y, x) in to.iter_mut().zip(from) {
        *y = real(*x, input)?;
    }
    Ok((to, rest))
}

pub(crate) fn narrow(from: &[f64], to: &mut [f32]) -> Result<(), Error<f64>> {
    for (y, x) in to.iter_mut().zip(from) {
        *y = single(*x)?;
    }
    Ok(())
}

#[cfg(test)]
pub(crate) fn agrees(exact: Result<Fraction, Error<f64>>, plain: f64) {
    let value = exact.map(nearest).unwrap();
    assert!(
        (value - plain).abs() <= plain.abs() * 1e-12,
        "exact {value}, plain {plain}"
    );
}

const _: () = {
    let _ = (
        (widen, narrow, fill::<i64>, single),
        (whole::<i64>, exact, ratio::<i64>, nearest, real::<i64>),
    );
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integers_at_the_limit_of_f64() {
        let limit = 9_007_199_254_740_992_i64;
        assert_eq!(real(limit, "x"), Ok(9_007_199_254_740_992.0));
        assert_eq!(real(-limit, "x"), Ok(-9_007_199_254_740_992.0));
        assert!(real(limit + 1, "x").is_err());
        assert!(real(-limit - 1, "x").is_err());
        assert_eq!(real(limit + 2, "x"), Ok(9_007_199_254_740_994.0));
        assert_eq!(real(1_u64 << 63, "x"), Ok(9_223_372_036_854_776_000.0));
        assert!(real(u64::MAX, "x").is_err());
        assert_eq!(real(i32::MIN, "x"), Ok(-2_147_483_648.0));
        assert_eq!(real(u32::MAX, "x"), Ok(4_294_967_295.0));
        assert_eq!(real(0, "x").map(f64::to_bits), Ok(0));
        assert!(real((1, 0), "x").is_err());
    }

    #[test]
    fn a_ratio_is_rounded_one_time() {
        for n in -40_i32..40 {
            for d in [1, 3, 7, 10, 49, 1000, 999_983, 2_147_483_647] {
                assert_eq!(
                    real((n.into(), d.into()), "x"),
                    Ok(f64::from(n) / f64::from(d))
                );
                assert_eq!(real((d.into(), 3), "x"), Ok(f64::from(d) / 3.0));
            }
        }
        assert_eq!(
            Fraction::new(1, i128::MAX).map(nearest),
            Some(f64::from_bits((1023 - 127) << 52))
        );
        assert_eq!(
            nearest(Fraction::from_int((1 << 53) + 1)),
            9_007_199_254_740_992.0
        );
        assert_eq!(
            Fraction::new((((1 << 53) + 1) << 60) + 1, 1 << 60).map(nearest),
            Some(9_007_199_254_740_994.0)
        );
    }

    #[test]
    fn exact_arithmetic_and_its_limits() {
        let of = |n, d| Fraction::new(n, d).unwrap();
        assert_eq!(of(1, 3).checked_add(of(1, 6)), Some(of(1, 2)));
        assert_eq!(of(1, 3).checked_sub(of(1, 3)), Some(of(0, 1)));
        assert_eq!(of(-2, 3).checked_mul(of(9, -4)), Some(of(3, 2)));
        assert_eq!(of(2, 3).checked_div(of(4, 9)), Some(of(3, 2)));
        assert_eq!(of(2, 3).checked_div(of(0, 9)), None);
        assert_eq!(of(i128::MAX, 1).checked_mul(of(2, 1)), None);
        assert_eq!(of(i128::MAX, 1).checked_add(of(1, 1)), None);
        assert!(exact(None).is_err());
        agrees(Ok(of(1, 3)), 1.0 / 3.0);
        assert_eq!((1, 3).to_fraction(), Fraction::new(1, 3));
        assert_eq!(Fraction::new(2, 6), Fraction::new(1, 3));
    }

    #[test]
    fn lists_and_single_precision() {
        let mut work = [0.0; 3];
        let (list, rest) = widen(&[0.5, 0.25], &mut work).unwrap();
        assert_eq!((list.len(), rest.len()), (2, 1));
        assert!(widen(&[0.0; 4], &mut work).is_err());
        assert!(fill(&[1_i64, (1 << 53) + 1], &mut work, "x").is_err());
        assert_eq!(single(0.1).map(f32::to_bits), Ok(0x3dcc_cccd));
        assert!(single(1e39).is_err());
        assert!(narrow(&[1e39], &mut [0.0]).is_err());
    }
}
