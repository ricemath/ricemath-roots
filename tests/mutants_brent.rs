//! Public Brent regression tests for interpolation and boundary decisions.
#![expect(
    clippy::float_cmp,
    clippy::unreadable_literal,
    reason = "lint standard v1 baseline: refactory clears it"
)]
use ricemath_roots::{Error, Options, Stop, brent::brent};
#[test]
fn secant_finds_an_exact_affine_root_in_one_step() {
    // Given an affine function, when interpolation is allowed, then its zero needs one step.
    for (a, b, zero) in [
        (0.0, 4.0, 1.0),
        (-4.0, 0.0, -1.0),
        (2.0, 10.0, 4.0),
        (-4.0, 4.0, 2.0),
    ] {
        for scale in [1.0, -1.0, 0.125, 1024.0] {
            let r = brent(|x| scale * (x - zero), a, b, &Options::default()).unwrap();
            assert_eq!(r.root, zero);
            assert_eq!(r.value, 0.0);
            assert_eq!(r.stop, Stop::ExactZero);
            assert_eq!((r.iterations, r.evaluations), (1, 3));
        }
    }
}
#[test]
fn equal_endpoint_residuals_keep_the_upper_estimate() {
    // Given a width exactly at tolerance and equal residuals, then no swap or step occurs.
    let mut o = Options::<f64>::default();
    o.xtol = 2.0;
    o.rtol = 0.0;
    let r = brent(|x| x - 1.0, 0.0, 2.0, &o).unwrap();
    assert_eq!((r.root, r.value, r.bracket), (2.0, 1.0, (0.0, 2.0)));
    assert_eq!(
        (r.stop, r.iterations, r.evaluations),
        (Stop::Tolerance, 0, 2)
    );
}
#[test]
fn exhausted_budget_returns_the_best_endpoint() {
    // Given a single bisection step, then the smaller residual determines the reported estimate.
    let mut o = Options::<f64>::default();
    o.max_iter = 1;
    assert_eq!(
        brent(|x| x * x - 2.0, 0.0, 2.0, &o),
        Err(Error::IterationLimit {
            best: 1.0,
            bracket: (1.0, 2.0),
            iterations: 1,
            evaluations: 3,
        })
    );
}
#[test]
fn binary_rescaling_preserves_the_entire_evaluation_path() {
    // Given changes of units by powers of two, then every evaluated point scales exactly.
    for power in [2, 3, 5, 9] {
        for budget in [3, 8, 20, 100] {
            let run = |unit: f64, ordinate: f64| {
                let mut o = Options::<f64>::default();
                o.xtol = unit * 0.000_000_953_674_316_406_25;
                o.rtol = 0.0;
                o.max_iter = budget;
                let mut path = Vec::new();
                let result = brent(
                    |x| {
                        let t = x / unit;
                        path.push(t.to_bits());
                        ordinate * (libm::pow(t, f64::from(power)) - 2.0)
                    },
                    0.0,
                    2.0 * unit,
                    &o,
                );
                (
                    path,
                    result.map(|r| (r.root / unit, r.stop, r.iterations, r.evaluations)),
                )
            };
            let expected = run(1.0, 1.0);
            for unit in [0.0625, 0.5, 2.0, 16.0] {
                for ordinate in [-1024.0, -0.125, 0.5, 256.0] {
                    let actual = run(unit, ordinate);
                    assert_eq!(
                        actual.0, expected.0,
                        "power={power}, budget={budget}, unit={unit}"
                    );
                    if let (Ok(actual), Ok(expected)) = (actual.1, expected.1) {
                        assert_eq!(actual, expected);
                    }
                }
            }
        }
    }
}
#[test]
fn cubic_inverse_interpolation_uses_three_distinct_ordinates() {
    // Given x^3-2, then the inverse quadratic through (1/2, -15/8),
    // (5/4, -3/64), and (2, 6) has its zero at 4954/3913.
    let expected = [0.0, 2.0, 0.5, 1.25, 4954.0 / 3913.0];
    let mut path = Vec::new();
    let result = brent(
        |x: f64| {
            path.push(x);
            if path.len() == expected.len() {
                f64::NAN
            } else {
                x * x * x - 2.0
            }
        },
        0.0,
        2.0,
        &Options::default(),
    );
    assert!(matches!(result, Err(Error::NonFiniteValue { .. })));
    assert_eq!(path.len(), expected.len());
    for (x, wanted) in path.into_iter().zip(expected) {
        assert!((x - wanted).abs() <= 2.0 * f64::EPSILON, "{x} != {wanted}");
    }
}
#[test]
fn square_secant_and_shrink_safeguard_have_exact_rational_targets() {
    // Given x^2-2, then midpoint, secant, and mandatory shrink steps visit 1, 4/3, 5/3.
    let expected = [0.0, 2.0, 1.0, 4.0 / 3.0, 5.0 / 3.0];
    let mut calls = 0;
    let result = brent(
        |x: f64| {
            let wanted = expected[calls];
            assert!(
                (x - wanted).abs() <= 2.0 * f64::EPSILON,
                "call {calls}: {x} != {wanted}"
            );
            calls += 1;
            if calls == expected.len() {
                f64::NAN
            } else {
                x * x - 2.0
            }
        },
        0.0,
        2.0,
        &Options::default(),
    );
    assert!(matches!(result, Err(Error::NonFiniteValue { .. })));
    assert_eq!(calls, expected.len());
}
#[test]
fn a_short_interpolation_step_is_raised_to_half_the_tolerance() {
    // Given a secant zero at 4/9 and xtol=1, then the next probe is the minimum step 1/2.
    let mut o = Options::<f64>::default();
    o.xtol = 1.0;
    o.rtol = 0.0;
    let mut calls = 0;
    let result = brent(
        |x| {
            calls += 1;
            match calls {
                1 => -0.125,
                2 => 1.0,
                _ => {
                    assert_eq!(x, 0.5);
                    f64::NAN
                }
            }
        },
        0.0,
        4.0,
        &o,
    );
    assert!(matches!(result, Err(Error::NonFiniteValue { x: 0.5, .. })));
    assert_eq!(calls, 3);
}
#[test]
fn rounded_away_steps_advance_one_float_in_both_directions() {
    // Given a nonzero secant movement below one ulp, then the next representable point is used.
    let mut o = Options::<f64>::default();
    o.xtol = 0.0;
    o.rtol = 0.0;
    for (best, other, next) in [
        (1.0, 2.0, f64::from_bits(1.0f64.to_bits() + 1)),
        (2.0, 1.0, f64::from_bits(2.0f64.to_bits() - 1)),
    ] {
        let mut path = Vec::new();
        let r = brent(
            |x| {
                path.push(x);
                if x == best { -1e-100 } else { 1.0 }
            },
            best,
            other,
            &o,
        )
        .unwrap();
        assert_eq!(path[2], next);
        assert_eq!(r.root, best);
        assert_eq!(r.stop, Stop::NoProgress);
        assert_eq!((r.iterations, r.evaluations), (1, 3));
    }
}
#[test]
fn underflowed_direction_product_uses_bisection() {
    // Given a tiny bracket whose direction product rounds to zero, then the midpoint is probed.
    let mut o = Options::<f64>::default();
    o.xtol = 0.0;
    o.rtol = 0.0;
    let mut calls = 0;
    let result = brent(
        |x| {
            calls += 1;
            match calls {
                1 => -1.0,
                2 => 3.0,
                _ => {
                    assert_eq!(x, 2e-200);
                    f64::NAN
                }
            }
        },
        0.0,
        4e-200,
        &o,
    );
    assert!(matches!(result, Err(Error::NonFiniteValue { .. })));
    assert_eq!(calls, 3);
}
#[test]
fn crossing_zero_resets_the_step_to_the_endpoint_distance() {
    // Given probes -1, 7, 1 with residuals -1, 3, 1/2, then the next secant probe is 1/3.
    let expected = [-1.0, 7.0, 1.0, 1.0 / 3.0];
    let values = [-1.0, 3.0, 0.5, f64::NAN];
    let mut calls = 0;
    let result = brent(
        |x: f64| {
            assert!((x - expected[calls]).abs() <= f64::EPSILON);
            let value = values[calls];
            calls += 1;
            value
        },
        -1.0,
        7.0,
        &Options::default(),
    );
    assert!(matches!(result, Err(Error::NonFiniteValue { .. })));
    assert_eq!(calls, 4);
}
#[test]
fn exactly_enough_halving_reserve_still_allows_a_secant_step() {
    // Given width/xtol=16 and seven steps, then four halvings plus two leave interpolation room.
    let mut o = Options::<f64>::default();
    o.xtol = 0.25;
    o.rtol = 0.0;
    o.max_iter = 7;
    let r = brent(|x| x - 1.0, 0.0, 4.0, &o).unwrap();
    assert_eq!(
        (r.root, r.stop, r.iterations, r.evaluations),
        (1.0, Stop::ExactZero, 1, 3)
    );
}
#[test]
fn translated_cubic_keeps_the_shrink_decision() {
    // Given (x-1)^3-2, then translation preserves the rational interpolation targets.
    // The sixth point is the secant zero through 5/4 and 4954/3913 in unshifted units.
    let expected = [
        0.0,
        2.0,
        0.5,
        1.25,
        4954.0 / 3913.0,
        1465437578.0 / 1163163121.0,
    ];
    let mut calls = 0;
    let result = brent(
        |x: f64| {
            assert!(
                (x - (1.0 + expected[calls])).abs() <= 8.0 * f64::EPSILON,
                "call {calls}: {x}"
            );
            calls += 1;
            let t = x - 1.0;
            if calls == expected.len() {
                f64::NAN
            } else {
                t * t * t - 2.0
            }
        },
        1.0,
        3.0,
        &Options::default(),
    );
    assert!(matches!(result, Err(Error::NonFiniteValue { .. })));
    assert_eq!(calls, expected.len());
}
#[test]
fn large_absolute_tolerance_keeps_a_valid_minimum_step() {
    // Given a secant zero at 24 and xtol=60 on [0,64], then the minimum step probes 30.
    let mut o = Options::<f64>::default();
    o.xtol = 60.0;
    o.rtol = 0.0;
    let mut calls = 0;
    let result = brent(
        |x| {
            calls += 1;
            match calls {
                1 => -3.0,
                2 => 5.0,
                _ => {
                    assert_eq!(x, 30.0);
                    f64::NAN
                }
            }
        },
        0.0,
        64.0,
        &o,
    );
    assert!(matches!(result, Err(Error::NonFiniteValue { .. })));
    assert_eq!(calls, 3);
}
#[test]
fn an_inverse_step_larger_than_half_the_recent_step_is_rejected() {
    // Given these ordinates, the inverse quadratic zero is 753/220; the safe probe is 13/4.
    let expected = [0.0, 4.0, 1.0, 2.5, 3.25];
    let values = [-1.0, 3.0, -1.0, -0.4375, f64::NAN];
    let mut calls = 0;
    let result = brent(
        |x| {
            assert_eq!(x, expected[calls]);
            let value = values[calls];
            calls += 1;
            value
        },
        0.0,
        4.0,
        &Options::default(),
    );
    assert!(matches!(result, Err(Error::NonFiniteValue { .. })));
    assert_eq!(calls, 5);
}
#[test]
fn a_proposal_at_the_acceptance_limit_keeps_bisection_history() {
    // Given an inverse zero at 27/8 exactly on the step limit, then two bisections follow.
    let expected = [0.0, 4.0, 1.5, 2.75, 3.375, 3.6875];
    let values = [-3.0, 5.0, -2.5, -1.0, -0.375, f64::NAN];
    let mut calls = 0;
    let result = brent(
        |x: f64| {
            assert!(
                (x - expected[calls]).abs() <= 4.0 * f64::EPSILON,
                "call {calls}: {x}"
            );
            let value = values[calls];
            calls += 1;
            value
        },
        0.0,
        4.0,
        &Options::default(),
    );
    assert!(matches!(result, Err(Error::NonFiniteValue { .. })));
    assert_eq!(calls, 6);
}
