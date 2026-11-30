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
fn interpolation_respects_affine_changes_of_units() {
    // Powers of two preserve the exact polynomial and all binary arithmetic.
    for power in [2, 3, 5, 9] {
        for tolerance in [0.0, 0.125, 0.5] {
            for limit in [1, 2, 3, 5, 12] {
                let mut reference = Vec::new();
                let base = toms748(
                    |x: f64| {
                        reference.push(x);
                        x.powi(power) - 2.0
                    },
                    0.0,
                    2.0,
                    &options(tolerance, limit),
                );
                for scale in [0.0625, 8.0] {
                    let mut changed = Vec::new();
                    let result = toms748(
                        |x: f64| {
                            changed.push(x / scale);
                            (x / scale).powi(power) - 2.0
                        },
                        0.0,
                        2.0 * scale,
                        &options(tolerance * scale, limit),
                    );
                    assert_eq!(
                        reference, changed,
                        "power={power}, tolerance={tolerance}, limit={limit}, scale={scale}"
                    );
                    assert_eq!(base.is_ok(), result.is_ok());
                }
            }
        }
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
fn exact_polynomial_roots_have_a_small_evaluation_budget() {
    for power in [2, 3, 5, 9] {
        let mut calls = 0;
        let r = toms748(
            |x: f64| {
                calls += 1;
                x.powi(power) - 1.0
            },
            0.0,
            2.0,
            &options(1e-12, 100),
        )
        .unwrap();
        assert!(r.evaluations <= 18, "power={power}: {r:?}");
        assert!((r.root - 1.0).abs() <= 1e-12);
        assert_eq!(r.evaluations, calls);
    }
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
