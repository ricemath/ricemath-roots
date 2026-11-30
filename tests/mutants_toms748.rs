//! Public observations of interpolation, safeguards, and cycle accounting.
use ricemath_roots::toms748::toms748;
use ricemath_roots::{Error, Options, Stop};
fn options(xtol: f64, max_iter: u32) -> Options<f64> {
    let mut o = Options::default();
    o.xtol = xtol;
    o.rtol = 0.0;
    o.max_iter = max_iter;
    o
}
#[test]
fn first_secant_and_iteration_limit_are_exact() {
    // The secant through (0,-1),(4,3) meets the axis at 1.
    let mut calls = Vec::new();
    let r = toms748(
        |x| {
            calls.push(x);
            x - 1.0
        },
        0.0,
        4.0,
        &options(0.0, 1),
    )
    .unwrap();
    assert_eq!(calls, [0.0, 4.0, 1.0]);
    assert_eq!(
        (r.root, r.value, r.iterations, r.evaluations, r.stop),
        (1.0, 0.0, 1, 3, Stop::ExactZero)
    );
    let r = toms748(|x| x * x - 2.0, 0.0, 2.0, &options(0.0, 1));
    assert_eq!(
        r,
        Err(Error::IterationLimit {
            best: 1.0,
            bracket: (1.0, 2.0),
            iterations: 1,
            evaluations: 3
        })
    );
}
#[test]
fn tolerance_selects_the_smaller_residual_including_ties() {
    for (left, right, expected) in [(-1.0, 1.0, 0.0), (-2.0, 1.0, 4.0), (-1.0, 2.0, 0.0)] {
        let r = toms748(
            |x| if x == 0.0 { left } else { right },
            0.0,
            4.0,
            &options(4.0, 1),
        )
        .unwrap();
        assert_eq!(
            (r.root, r.iterations, r.evaluations, r.stop),
            (expected, 0, 2, Stop::Tolerance)
        );
    }
}
#[test]
fn secant_is_kept_a_half_tolerance_from_each_endpoint() {
    for (a, b, root, expected) in [
        (0.0, 8.0, 0.25, 1.0),
        (0.0, 8.0, 7.75, 7.0),
        (-8.0, 0.0, -7.75, -7.0),
        (-8.0, 0.0, -0.25, -1.0),
    ] {
        let mut calls = Vec::new();
        let _ = toms748(
            |x| {
                calls.push(x);
                x - root
            },
            a,
            b,
            &options(2.0, 1),
        );
        assert_eq!(calls, [a, b, expected]);
    }
}
#[test]
fn quadratic_interpolation_has_two_newton_corrections() {
    // For x²-1 on [0,2], the secant gives 1/2. The interpolating
    // quadratic is x²-1 itself: Newton from 2 gives 5/4 then 41/40.
    let mut calls = Vec::new();
    let r = toms748(
        |x| {
            calls.push(x);
            if calls.len() == 4 {
                f64::NAN
            } else {
                x * x - 1.0
            }
        },
        0.0,
        2.0,
        &options(0.0, 2),
    );
    assert_eq!(calls.len(), 4);
    assert_eq!(calls[2], 0.5);
    assert!((calls[3] - 41.0 / 40.0).abs() <= 2.0 * f64::EPSILON);
    assert!(matches!(r, Err(Error::NonFiniteValue { .. })));
}
#[test]
fn cubic_inverse_interpolation_uses_four_distinct_ordinates() {
    // Prescribed observations define a quadratic x²/2-x/2-1;
    // its two Newton corrections from 2 give 3/2, then 17/12.
    // The inverse cubic through (0,-1),(2,1),(1,-1/2),(17/12,1/4)
    // has its zero at 181/135 by exact Lagrange interpolation.
    let values = [-1.0, 1.0, -0.5, 0.25, f64::NAN];
    let mut calls = Vec::new();
    let result = toms748(
        |x| {
            calls.push(x);
            values[calls.len() - 1]
        },
        0.0,
        2.0,
        &options(0.0, 3),
    );
    assert_eq!(calls.len(), 5);
    for (x, expected) in calls
        .iter()
        .zip([0.0, 2.0, 1.0, 17.0 / 12.0, 181.0 / 135.0])
    {
        assert!((x - expected).abs() < 16.0 * f64::EPSILON);
    }
    assert!(matches!(result, Err(Error::NonFiniteValue { .. })));
}
#[test]
fn double_secant_acceptance_and_completed_cycle_accounting() {
    for last_value in [0.5, 2.0, 8.0] {
        let values = [-1.0, 1.0, -0.5, 0.25, last_value, -0.125];
        let mut calls = Vec::new();
        let result = toms748(
            |x| {
                calls.push(x);
                assert!(
                    calls.len() <= 6,
                    "a sufficiently contracted cycle needs no extra bisection"
                );
                values[calls.len() - 1]
            },
            0.0,
            2.0,
            &options(0.0, 2),
        );
        let expected = if last_value == 2.0 {
            1.0 + (2.0 / 5.0) * (181.0 / 135.0 - 1.0)
        } else {
            (1.0 + 181.0 / 135.0) * 0.5
        };
        assert!((calls[5] - expected).abs() < 16.0 * f64::EPSILON);
        assert!(matches!(
            result,
            Err(Error::IterationLimit {
                iterations: 2,
                evaluations: 6,
                ..
            })
        ));
    }
}
#[test]
fn repeated_ordinates_use_the_quadratic_then_bisect_an_overshoot() {
    let mut calls = Vec::new();
    let result = toms748(
        |x| {
            calls.push(x);
            if calls.len() == 6 {
                f64::NAN
            } else if x < 0.75 {
                -1.0
            } else {
                1.0
            }
        },
        0.0,
        2.0,
        &options(0.0, 2),
    );
    // The quadratic -x²+3x-1 gives Newton probes 1/3, then 8/21.
    assert!((calls[3] - 8.0 / 21.0).abs() <= f64::EPSILON);
    // Equal-magnitude ordinates put the double secant at the other endpoint;
    // the overshoot safeguard must instead evaluate the bracket midpoint.
    assert_eq!(calls[5], (calls[3] + calls[4]) * 0.5);
    assert!(matches!(result, Err(Error::NonFiniteValue { .. })));
}
#[test]
fn insufficient_cycle_contraction_requires_an_extra_bisection() {
    // Translation must not change the decision to bisect after a cycle.
    for offset in [0.0, 8.0, -8.0] {
        let values = [-1.0, 1023.0, -0.5, -0.25, -200.0, -128.0, -64.0];
        let mut calls = Vec::new();
        let result = toms748(
            |x| {
                calls.push(x);
                values[calls.len() - 1]
            },
            offset,
            offset + 2.0,
            &options(0.0, 2),
        );
        assert_eq!(calls.len(), 7, "{calls:?}: {result:?}");
        assert_eq!(calls[6], (calls[5] + offset + 2.0) * 0.5);
        assert!(matches!(
            result,
            Err(Error::IterationLimit {
                iterations: 2,
                evaluations: 7,
                ..
            })
        ));
    }
}
#[test]
fn endpoint_margin_is_capped_at_a_quarter_width() {
    for (a, b, root, expected) in [
        (0.0, 8.0, 0.25, 2.0),
        (0.0, 8.0, 7.75, 6.0),
        (-8.0, 0.0, -7.75, -6.0),
        (-8.0, 0.0, -0.25, -2.0),
    ] {
        let mut calls = Vec::new();
        let r = toms748(
            |x| {
                calls.push(x);
                x - root
            },
            a,
            b,
            &options(6.0, 1),
        )
        .unwrap();
        assert_eq!(calls, [a, b, expected]);
        assert_eq!(
            (r.stop, r.iterations, r.evaluations),
            (Stop::Tolerance, 1, 3)
        );
    }
}
#[test]
fn an_outside_cubic_is_replaced_by_quadratic_interpolation() {
    // On x²-1 the inverse cubic at the fifth evaluation exceeds 41/40;
    // three Newton corrections on the exact quadratic instead reach 1.
    let mut calls = Vec::new();
    let _ = toms748(
        |x| {
            calls.push(x);
            if calls.len() == 5 {
                f64::NAN
            } else {
                x * x - 1.0
            }
        },
        0.0,
        2.0,
        &options(0.0, 3),
    );
    assert_eq!(calls.len(), 5);
    assert!((calls[4] - 1.0).abs() <= 4.0 * f64::EPSILON);
}
#[test]
fn a_rounded_endpoint_secant_is_clamped_to_the_next_float() {
    for reverse in [false, true] {
        let mut calls = Vec::new();
        let _ = toms748(
            |x| {
                calls.push(x);
                if calls.len() == 3 {
                    f64::NAN
                } else if (x == 0.0) != reverse {
                    -f64::from_bits(1)
                } else {
                    f64::MAX
                }
            },
            0.0,
            1.0,
            &options(0.0, 1),
        );
        let expected = if reverse {
            1.0 - f64::EPSILON / 2.0
        } else {
            f64::from_bits(1)
        };
        assert_eq!(calls, [0.0, 1.0, expected]);
    }
}
fn prescribed(values: &[f64], a: f64, b: f64) -> Vec<f64> {
    let mut calls = Vec::new();
    let _ = toms748(
        |x| {
            calls.push(x);
            values[calls.len() - 1]
        },
        a,
        b,
        &options(0.0, 3),
    );
    calls
}
#[test]
fn double_secant_threshold_equalities_preserve_binary_rounding() {
    for (ratio, expected) in [
        (3.0, 0.5 - 3.0 * 2.0_f64.powi(-54)),
        (7.0, 0.25 - 2.0_f64.powi(-53)),
    ] {
        let calls = prescribed(
            &[
                -2.0_f64.powi(256),
                1.0,
                1.0,
                -2.0_f64.powi(512),
                ratio * 2.0_f64.powi(512),
                f64::NAN,
            ],
            -1.0,
            1.0,
        );
        // Before the double secant a=-2^-54 and b=1-2^-52. Ratios 1:3
        // and 1:7 put its length exactly at the upper and lower limits.
        // Binary rounding gives 1/2-3*2^-54 and 1/4-2^-53 respectively.
        assert_eq!(calls[5].to_bits(), expected.to_bits());
    }
}
#[test]
fn an_equal_ordinate_overshoot_uses_the_midpoint() {
    let calls = prescribed(&[-1.0, 1.0, 1.0, 1.0, 1.0, f64::NAN], 0.0, 1.0);
    assert_eq!(calls[5], calls[4] * 0.5);
}
#[test]
fn a_cubic_rounded_to_an_endpoint_still_uses_the_quadratic() {
    let calls = prescribed(
        &[
            -2.0_f64.powi(1000),
            1.0,
            2.0_f64.powi(-32),
            -65536.0,
            f64::NAN,
        ],
        0.0,
        1.0,
    );
    // The rejected cubic rounds to b; the quadratic rounds to a.
    assert_eq!(calls[4], ricemath_roots::Float::next_up(calls[3]));
    let calls = prescribed(
        &[
            -1.0,
            1.0,
            -1.0,
            1.0,
            1.0,
            -2.0,
            -2.0_f64.powi(-64),
            f64::NAN,
        ],
        1.0,
        2.0,
    );
    // At a rounded-to-a cubic, three quadratic corrections still make
    // a resolvable step instead of moving only one representable value.
    assert!(calls[7] > ricemath_roots::Float::next_up(calls[6]));
}
#[test]
fn a_nonfinite_quadratic_uses_the_midpoint() {
    let calls = prescribed(
        &[
            -1.0,
            0.5,
            2.0_f64.powi(512),
            -1.0,
            -1.0,
            2.0_f64.powi(64),
            2.0_f64.powi(64),
            f64::NAN,
        ],
        -1.0,
        1.0,
    );
    assert_eq!(calls[7], (calls[4] + calls[6]) * 0.5);
}
#[test]
fn an_outside_quadratic_uses_the_midpoint() {
    let calls = prescribed(
        &[
            -7.0 * 2.0_f64.powi(-438),
            2.0_f64.powi(-414),
            2.0_f64.powi(-512),
            2.0_f64.powi(-157),
            -2.0_f64.powi(-256),
            -2.0_f64.powi(-128),
            2.0_f64.powi(-122),
            f64::NAN,
        ],
        1.0,
        2.0,
    );
    assert_eq!(calls[7], (calls[5] + calls[6]) * 0.5);
}
