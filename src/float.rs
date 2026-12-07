//! The float trait of the crate: the shared core trait, plus the crate rules that differ from it.
//!
//! The trait [`Float`] is the one of the shared number crate (alias `num_core`): sealed, so only
//! `f32` and `f64` implement it. The core `min`, `max`, midpoint and sign rules differ from the
//! rules of the solvers, so the functions below keep the old rules (same bits, same NaN
//! handling). Every function that is not exact in IEEE 754 arithmetic goes through `libm`.

pub use num_core::Float;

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

/// A [`Float`] that the batch solvers accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it. It selects the batch kernels of the
/// type.
pub trait BatchFloat: Float + private::Sealed {}
impl BatchFloat for f32 {}
impl BatchFloat for f64 {}

/// The smaller of two values; if `a` is NaN, `b` (the rule of the solvers).
#[must_use]
pub(crate) fn min<T: Float>(a: T, b: T) -> T {
    if a.is_nan() || b < a { b } else { a }
}

/// The larger of two values; if `a` is NaN, `b` (the rule of the solvers).
#[must_use]
pub(crate) fn max<T: Float>(a: T, b: T) -> T {
    if a.is_nan() || b > a { b } else { a }
}

/// The midpoint of `a` and `b`, without overflow for finite inputs.
#[must_use]
pub(crate) fn midpoint<T: Float>(a: T, b: T) -> T {
    let m = (a + b) * T::HALF;
    if m.is_finite() {
        m
    } else {
        a * T::HALF + b * T::HALF
    }
}

/// True when `a` and `b` have strictly opposite signs (zero has no sign here).
pub(crate) fn opposite_signs<T: Float>(a: T, b: T) -> bool {
    (a < T::ZERO && b > T::ZERO) || (a > T::ZERO && b < T::ZERO)
}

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
        for value in [f64::MAX, f64::INFINITY] {
            for negative in [false, true] {
                let input = if negative { -value } else { value };
                let actual = <f32 as Float>::from_f64(input);
                assert!(actual.is_infinite());
                assert_eq!(actual.is_sign_negative(), negative);
            }
        }
        assert!(<f32 as Float>::from_f64(f64::NAN).is_nan());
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
