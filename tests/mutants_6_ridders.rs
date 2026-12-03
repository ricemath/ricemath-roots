//! Boundary checks for the endpoint invariant behind the equivalent Ridders mutant.

use ricemath_roots::{Error, Options, Stop, ridders};

macro_rules! endpoint_boundaries {
    ($module:ident, $float:ty) => {
        mod $module {
            use super::*;

            #[test]
            fn equal_nonzero_values_are_rejected_before_iteration() {
                // Given equal finite nonzero values, when solving in either endpoint
                // order, then no correction is attempted and both evaluations are reported.
                let tiny = <$float>::from_bits(1);
                let minus_one: $float = -1.0;
                let one: $float = 1.0;
                for value in [tiny, -tiny, 1.0, -1.0, <$float>::MAX, -<$float>::MAX] {
                    for (a, b) in [(-1.0, 1.0), (1.0, -1.0)] {
                        let mut calls = 0;
                        let result = ridders(
                            |_| {
                                calls += 1;
                                value
                            },
                            a,
                            b,
                            &Options::default(),
                        );
                        match result {
                            Err(Error::NoSignChange { lo, hi, f_lo, f_hi }) => {
                                assert_eq!(lo.to_bits(), minus_one.to_bits());
                                assert_eq!(hi.to_bits(), one.to_bits());
                                assert_eq!(f_lo.to_bits(), value.to_bits());
                                assert_eq!(f_hi.to_bits(), value.to_bits());
                            }
                            other => panic!("expected equal values to be rejected, got {other:?}"),
                        }
                        assert_eq!(calls, 2);
                    }
                }
            }

            #[test]
            fn signed_zero_at_either_endpoint_exits_before_iteration() {
                // Given either signed zero at an endpoint, when solving, then the
                // exact-zero result preserves its bits and makes no midpoint call.
                let zeros: [$float; 2] = [0.0, -0.0];
                for zero in zeros {
                    for zero_at_lo in [false, true] {
                        let mut calls = 0;
                        let root = ridders(
                            |x: $float| {
                                calls += 1;
                                if x.is_sign_negative() == zero_at_lo {
                                    zero
                                } else {
                                    1.0
                                }
                            },
                            1.0,
                            -1.0,
                            &Options::default(),
                        )
                        .unwrap();
                        let expected: $float = if zero_at_lo { -1.0 } else { 1.0 };
                        assert_eq!(root.root.to_bits(), expected.to_bits());
                        assert_eq!(root.value.to_bits(), zero.to_bits());
                        assert_eq!(root.bracket.0.to_bits(), expected.to_bits());
                        assert_eq!(root.bracket.1.to_bits(), expected.to_bits());
                        assert_eq!(root.stop, Stop::ExactZero);
                        assert_eq!(root.iterations, 0);
                        assert_eq!(root.evaluations, if zero_at_lo { 1 } else { 2 });
                        assert_eq!(root.evaluations, calls);
                    }
                }
            }
        }
    };
}

endpoint_boundaries!(binary32, f32);
endpoint_boundaries!(binary64, f64);
