//! Equality boundaries for the endpoint values used by Ridders' correction.
//!
//! The `f_lo > f_hi` to `f_lo >= f_hi` mutant in `correction` is equivalent:
//! `start` admits only finite nonzero values of opposite signs, and each bracket
//! update preserves that invariant, so the endpoint values cannot be equal.
//! These tests cover the equality cases rejected before the correction runs.

use ricemath_roots::{Error, Float, Options, Stop, ridders};

fn equal_nonzero_endpoints<T: Float>() {
    for value in [-T::ONE, T::ONE] {
        let mut calls = 0;
        // Given equal nonzero endpoint values, when solving, then reject the
        // bracket before evaluating a midpoint or an exponential correction.
        let result = ridders(
            |_| {
                calls += 1;
                assert!(calls <= 2, "equal endpoints must not reach the correction");
                value
            },
            T::ZERO,
            T::ONE,
            &Options::default(),
        );
        match result {
            Err(Error::NoSignChange { lo, hi, f_lo, f_hi }) => {
                assert_eq!((lo, hi), (T::ZERO, T::ONE));
                assert_eq!((f_lo, f_hi), (value, value));
            }
            other => panic!("expected no sign change, got {other:?}"),
        }
        assert_eq!(calls, 2);
    }
}

fn zero_endpoint<T: Float>() {
    for value in [T::ZERO, -T::ZERO] {
        let mut calls = 0;
        // Given a signed zero at the first endpoint, when solving, then return
        // that exact zero without reaching the second endpoint or correction.
        let root = ridders(
            |_| {
                calls += 1;
                assert_eq!(calls, 1, "zero must return before the correction");
                value
            },
            T::ZERO,
            T::ONE,
            &Options::default(),
        )
        .unwrap();
        assert_eq!(root.root, T::ZERO);
        assert_eq!(root.value.is_sign_negative(), value.is_sign_negative());
        assert_eq!(root.bracket, (T::ZERO, T::ZERO));
        assert_eq!(root.stop, Stop::ExactZero);
        assert_eq!((root.iterations, root.evaluations, calls), (0, 1, 1));
    }
}

fn zero_second_endpoint<T: Float>() {
    for value in [T::ZERO, -T::ZERO] {
        let mut calls = 0;
        // Given a signed zero at the second endpoint, when solving, then return
        // it after two evaluations without reaching the correction.
        let root = ridders(
            |_| {
                calls += 1;
                match calls {
                    1 => T::ONE,
                    2 => value,
                    _ => panic!("zero must return before the correction"),
                }
            },
            T::ZERO,
            T::ONE,
            &Options::default(),
        )
        .unwrap();
        assert_eq!(root.root, T::ONE);
        assert_eq!(root.value, T::ZERO);
        assert_eq!(root.value.is_sign_negative(), value.is_sign_negative());
        assert_eq!(root.bracket, (T::ONE, T::ONE));
        assert_eq!(root.stop, Stop::ExactZero);
        assert_eq!((root.iterations, root.evaluations, calls), (0, 2, 2));
    }
}

#[test]
fn equal_nonzero_endpoints_never_reach_the_correction() {
    equal_nonzero_endpoints::<f32>();
    equal_nonzero_endpoints::<f64>();
}

#[test]
fn signed_zero_returns_before_the_correction() {
    zero_endpoint::<f32>();
    zero_endpoint::<f64>();
    zero_second_endpoint::<f32>();
    zero_second_endpoint::<f64>();
}
