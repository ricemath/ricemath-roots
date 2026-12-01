//! The float trait of the crate: the operations that the solvers need, for `f32` and `f64`.
//!
//! Design point R1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic (`sqrt`, `powf`, `log2`) goes
//! through the crate `libm`, so a solver gives the same bits on every platform.

#![expect(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    trivial_numeric_casts,
    reason = "lint standard v1 baseline: refactory clears it"
)]
use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    use crate::Options;
    pub trait Sealed: Sized {
        fn bisect_propose(
            input: [&[Self]; 4],
            options: &Options<Self>,
            next: &mut [Self],
            code: &mut [u8],
        );
        fn chandrupatla_propose(
            input: [&[Self]; 6],
            options: &Options<Self>,
            next: &mut [Self],
            code: &mut [u8],
        );
    }
    macro_rules! sealed {
        ($t:ty, $bisect:ident, $chand:ident) => {
            impl Sealed for $t {
                fn bisect_propose(
                    input: [&[Self]; 4],
                    options: &Options<Self>,
                    next: &mut [Self],
                    code: &mut [u8],
                ) {
                    crate::simd::$bisect(input, options, next, code);
                }
                fn chandrupatla_propose(
                    input: [&[Self]; 6],
                    options: &Options<Self>,
                    next: &mut [Self],
                    code: &mut [u8],
                ) {
                    crate::simd::$chand(input, options, next, code);
                }
            }
        };
    }
    sealed!(f32, bisect_propose_f32, chandrupatla_propose_f32);
    sealed!(f64, bisect_propose_f64, chandrupatla_propose_f64);
}

/// A binary floating-point type that the solvers accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
pub trait Float:
    Copy
    + Debug
    + Display
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// 2.
    const TWO: Self;
    /// 1/2.
    const HALF: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The largest finite value.
    const MAX: Self;
    /// The smallest positive normal value.
    const MIN_POSITIVE: Self;
    /// Positive infinity.
    const INFINITY: Self;
    /// A quiet NaN.
    const NAN: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;

    /// The value nearest to `v`.
    #[must_use]
    fn from_f64(v: f64) -> Self;
    /// The value as `f64` (exact).
    fn to_f64(self) -> f64;
    /// The value nearest to `v`.
    #[must_use]
    fn from_u32(v: u32) -> Self;
    /// The absolute value.
    #[must_use]
    fn abs(self) -> Self;
    /// The value with the magnitude of `self` and the sign of `sign`.
    #[must_use]
    fn copysign(self, sign: Self) -> Self;
    /// The square root (libm).
    #[must_use]
    fn sqrt(self) -> Self;
    /// `self` raised to the power `e` (libm).
    #[must_use]
    fn powf(self, e: Self) -> Self;
    /// The base-2 logarithm (libm).
    #[must_use]
    fn log2(self) -> Self;
    /// The smallest integer value not less than `self`.
    #[must_use]
    fn ceil(self) -> Self;
    /// The largest integer value not greater than `self`.
    #[must_use]
    fn floor(self) -> Self;
    /// The smaller of two values; if one is NaN, the other.
    #[must_use]
    fn min(self, other: Self) -> Self;
    /// The larger of two values; if one is NaN, the other.
    #[must_use]
    fn max(self, other: Self) -> Self;
    /// True for NaN.
    fn is_nan(self) -> bool;
    /// True when the value is neither infinite nor NaN.
    fn is_finite(self) -> bool;
    /// True when the sign bit is set (also for -0.0).
    fn is_sign_negative(self) -> bool;
    /// The next larger value (the identity for +inf and NaN; the smallest positive
    /// subnormal for both zeros).
    #[must_use]
    fn next_up(self) -> Self;
    /// The next smaller value (the identity for -inf and NaN).
    #[must_use]
    fn next_down(self) -> Self;

    /// The midpoint of `a` and `b`, without overflow for finite inputs.
    #[must_use]
    fn midpoint(a: Self, b: Self) -> Self {
        let m = (a + b) * Self::HALF;
        if m.is_finite() {
            m
        } else {
            a * Self::HALF + b * Self::HALF
        }
    }

    /// True when `a` and `b` have strictly opposite signs (zero has no sign here).
    fn opposite_signs(a: Self, b: Self) -> bool {
        (a < Self::ZERO && b > Self::ZERO) || (a > Self::ZERO && b < Self::ZERO)
    }
}

macro_rules! impl_float {
    ($t:ty, $bits:ty, $sqrt:path, $pow:path, $log2:path, $ceil:path, $floor:path, $copysign:path) => {
        impl Float for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const TWO: Self = 2.0;
            const HALF: Self = 0.5;
            const EPSILON: Self = <$t>::EPSILON;
            const MAX: Self = <$t>::MAX;
            const MIN_POSITIVE: Self = <$t>::MIN_POSITIVE;
            const INFINITY: Self = <$t>::INFINITY;
            const NAN: Self = <$t>::NAN;
            const MANTISSA_DIGITS: u32 = <$t>::MANTISSA_DIGITS;

            #[inline]
            fn from_f64(v: f64) -> Self {
                v as $t
            }
            #[inline]
            fn to_f64(self) -> f64 {
                f64::from(self)
            }
            #[inline]
            fn from_u32(v: u32) -> Self {
                v as $t
            }
            #[inline]
            fn abs(self) -> Self {
                <$t>::from_bits(self.to_bits() & !(1 << (<$bits>::BITS - 1)))
            }
            #[inline]
            fn copysign(self, sign: Self) -> Self {
                $copysign(self, sign)
            }
            #[inline]
            fn sqrt(self) -> Self {
                $sqrt(self)
            }
            #[inline]
            fn powf(self, e: Self) -> Self {
                $pow(self, e)
            }
            #[inline]
            fn log2(self) -> Self {
                $log2(self)
            }
            #[inline]
            fn ceil(self) -> Self {
                $ceil(self)
            }
            #[inline]
            fn floor(self) -> Self {
                $floor(self)
            }
            #[inline]
            fn min(self, other: Self) -> Self {
                if self.is_nan() || other < self {
                    other
                } else {
                    self
                }
            }
            #[inline]
            fn max(self, other: Self) -> Self {
                if self.is_nan() || other > self {
                    other
                } else {
                    self
                }
            }
            #[inline]
            fn is_nan(self) -> bool {
                <$t>::is_nan(self)
            }
            #[inline]
            fn is_finite(self) -> bool {
                <$t>::is_finite(self)
            }
            #[inline]
            fn is_sign_negative(self) -> bool {
                <$t>::is_sign_negative(self)
            }
            fn next_up(self) -> Self {
                if self.is_nan() || self == <$t>::INFINITY {
                    return self;
                }
                if self == 0.0 {
                    return <$t>::from_bits(1);
                }
                let bits = self.to_bits();
                if self > 0.0 {
                    <$t>::from_bits(bits + 1)
                } else {
                    <$t>::from_bits(bits - 1)
                }
            }
            fn next_down(self) -> Self {
                -Float::next_up(-self)
            }
        }
    };
}

impl_float!(
    f32,
    u32,
    libm::sqrtf,
    libm::powf,
    libm::log2f,
    libm::ceilf,
    libm::floorf,
    libm::copysignf
);
impl_float!(
    f64,
    u64,
    libm::sqrt,
    libm::pow,
    libm::log2,
    libm::ceil,
    libm::floor,
    libm::copysign
);

#[cfg(test)]
mod tests {
    use super::Float;

    #[test]
    fn next_up_and_down_step_one_value() {
        assert_eq!(Float::next_up(1.0_f64), 1.0 + f64::EPSILON);
        assert_eq!(Float::next_down(1.0_f64), 1.0 - f64::EPSILON / 2.0);
        assert_eq!(Float::next_up(-0.0_f64), f64::from_bits(1));
        assert_eq!(Float::next_down(0.0_f32), -f32::from_bits(1));
        assert_eq!(Float::next_up(f64::MAX), f64::INFINITY);
        assert_eq!(Float::next_up(-f32::INFINITY), -f32::MAX);
    }

    #[test]
    fn midpoint_does_not_overflow() {
        assert_eq!(<f64 as Float>::midpoint(-f64::MAX, f64::MAX), 0.0);
        assert_eq!(<f64 as Float>::midpoint(f64::MAX, f64::MAX), f64::MAX);
        assert_eq!(<f32 as Float>::midpoint(1.0, 2.0), 1.5);
    }

    #[test]
    fn opposite_signs_treats_zero_as_no_sign() {
        assert!(<f64 as Float>::opposite_signs(-1.0, 2.0));
        assert!(!<f64 as Float>::opposite_signs(0.0, 2.0));
        assert!(!<f64 as Float>::opposite_signs(-0.0, -2.0));
        assert!(!<f64 as Float>::opposite_signs(f64::NAN, 2.0));
    }

    #[test]
    fn libm_functions_are_used() {
        assert_eq!(Float::sqrt(4.0_f64), 2.0);
        assert_eq!(Float::powf(2.0_f32, 10.0), 1024.0);
        assert_eq!(Float::log2(8.0_f64), 3.0);
        assert_eq!(Float::copysign(3.0_f64, -0.0), -3.0);
        assert_eq!(Float::abs(-0.0_f64).to_bits(), 0);
    }
}
