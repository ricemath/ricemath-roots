//! The float trait of the crate: the operations that the solvers need, for `f32` and `f64`.
//!
//! Design point R1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic (`sqrt`, `powf`, `log2`) goes
//! through the crate `libm`, so a solver gives the same bits on every platform.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    use crate::Options;
    type Propose<T, const N: usize> = fn([&[T]; N], &Options<T>, &mut [T], &mut [u8]);
    pub trait Sealed: Sized {
        const BISECT: Propose<Self, 4>;
        const CHANDRUPATLA: Propose<Self, 6>;
    }
    impl Sealed for f32 {
        #[cfg(feature = "simd")]
        const BISECT: Propose<Self, 4> = crate::simd::bisect_propose_f32;
        #[cfg(not(feature = "simd"))]
        const BISECT: Propose<Self, 4> = crate::batch::kernel::bisect_propose;
        #[cfg(feature = "simd")]
        const CHANDRUPATLA: Propose<Self, 6> = crate::simd::chandrupatla_propose_f32;
        #[cfg(not(feature = "simd"))]
        const CHANDRUPATLA: Propose<Self, 6> = crate::batch::kernel::chandrupatla_propose;
    }
    impl Sealed for f64 {
        #[cfg(feature = "simd")]
        const BISECT: Propose<Self, 4> = crate::simd::bisect_propose_f64;
        #[cfg(not(feature = "simd"))]
        const BISECT: Propose<Self, 4> = crate::batch::kernel::bisect_propose;
        #[cfg(feature = "simd")]
        const CHANDRUPATLA: Propose<Self, 6> = crate::simd::chandrupatla_propose_f64;
        #[cfg(not(feature = "simd"))]
        const CHANDRUPATLA: Propose<Self, 6> = crate::batch::kernel::chandrupatla_propose;
    }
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

// Round the binary64 significand to binary32 with ties to even, including
// subnormal results. Integer operations avoid a lossy numeric cast.
fn narrow_f64(value: f64) -> f32 {
    let bits = value.to_bits();
    let sign = u32::try_from(bits >> 32).unwrap_or(0) & 0x8000_0000;
    let exponent = (bits >> 52) & 0x7ff;
    let fraction = bits & 0x000f_ffff_ffff_ffff;
    // Biased binary64 exponents 897 and 1150 bound binary32 normal values;
    // 873 includes the midpoint between zero and its smallest subnormal.
    let magnitude = if exponent == 0x7ff {
        let payload = u32::try_from(fraction >> 29).unwrap_or(0);
        0x7f80_0000 | payload | if fraction == 0 { 0 } else { 0x0040_0000 }
    } else if exponent > 1150 {
        0x7f80_0000
    } else if exponent < 873 {
        0
    } else {
        let significand = fraction | (1 << 52);
        let shift = if exponent < 897 { 926 - exponent } else { 29 };
        let retained = significand >> shift;
        let discarded = significand & ((1 << shift) - 1);
        let halfway = 1 << (shift - 1);
        let rounded = retained
            + u64::from(discarded > halfway || (discarded == halfway && retained & 1 != 0));
        let biased = if exponent < 897 {
            0
        } else {
            (exponent - 897) << 23
        };
        u32::try_from(biased + rounded).unwrap_or(0)
    };
    f32::from_bits(sign | magnitude)
}

fn u32_to_f32(value: u32) -> f32 {
    narrow_f64(f64::from(value))
}

macro_rules! impl_float {
    ($t:ty, $bits:ty, $from_f64:path, $from_u32:path, $sqrt:path, $pow:path, $log2:path, $ceil:path, $floor:path, $copysign:path) => {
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
                $from_f64(v)
            }
            #[inline]
            fn to_f64(self) -> f64 {
                f64::from(self)
            }
            #[inline]
            fn from_u32(v: u32) -> Self {
                $from_u32(v)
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
    narrow_f64,
    u32_to_f32,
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
    core::convert::identity,
    f64::from,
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

    // Given adjacent binary32 values, narrowing their midpoint uses ties to even;
    // values one binary64 step to either side round to the corresponding neighbor.
    #[test]
    fn narrowing_rounds_boundaries_and_midpoints() {
        for exponent in 0..255_u32 {
            for fraction in [0, 1, 0x003f_ffff, 0x007f_fffe] {
                let bits = (exponent << 23) | fraction;
                let lo = f32::from_bits(bits);
                let hi = f32::from_bits(bits + 1);
                let midpoint = <f64 as Float>::midpoint(f64::from(lo), f64::from(hi));
                let even = if bits & 1 == 0 { bits } else { bits + 1 };
                for sign in [1.0, -1.0] {
                    let expected_sign = if sign < 0.0 { 1 << 31 } else { 0 };
                    for (input, expected) in [
                        (f64::from(lo), bits),
                        (f64::from(hi), bits + 1),
                        (midpoint, even),
                        (Float::next_down(midpoint), bits),
                        (Float::next_up(midpoint), bits + 1),
                    ] {
                        assert_eq!(
                            <f32 as Float>::from_f64(input * sign).to_bits(),
                            expected | expected_sign,
                        );
                    }
                }
            }
        }
        for value in [
            0.0,
            -0.0,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::MAX,
            -f64::MAX,
        ] {
            let expected = if value == 0.0 {
                value
            } else {
                f64::INFINITY.copysign(value)
            };
            assert_eq!(
                f64::from(<f32 as Float>::from_f64(value)).to_bits(),
                expected.to_bits()
            );
        }
        assert!(<f32 as Float>::from_f64(f64::NAN).is_nan());
        assert_eq!(
            <f64 as Float>::from_f64(-0.0).to_bits(),
            (-0.0_f64).to_bits()
        );
    }

    #[test]
    fn integer_conversion_rounds_at_binary32_precision() {
        for value in [0_u32, 1, 65535, 65536, 16_777_215, 16_777_216] {
            assert_eq!(f64::from(<f32 as Float>::from_u32(value)), f64::from(value));
            assert_eq!(<f64 as Float>::from_u32(value), f64::from(value));
        }
        for (input, expected) in [
            (16_777_217, 16_777_216.0_f32),
            (16_777_219, 16_777_220.0),
            (u32::MAX, f32::from_bits(0x4f80_0000)),
        ] {
            assert_eq!(
                <f32 as Float>::from_u32(input).to_bits(),
                expected.to_bits()
            );
        }
    }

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
