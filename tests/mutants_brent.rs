//! Public Brent regression tests for interpolation and boundary decisions.
use ricemath_roots::{Error, Options, Stop, brent::brent};

#[test]
fn secant_finds_an_exact_affine_root_in_one_step() {
    // Given an affine function, when interpolation is allowed, then its zero needs one step.
    for (a, b, zero) in [
        (0.0, 4.0, 1.0),
        (-4.0, 0.0, -1.0),
        (2.0, 10.0, 4.0),
        (-4.0, 4.0, 1.0),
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
