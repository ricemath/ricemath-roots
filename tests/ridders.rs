//! Ridders against the fixture routes O, X and P, and API edge cases.

mod common;

use ricemath_roots::{Error, Float, Options, Stop, ridders::ridders};

#[test]
fn ridders_replays_the_f64_fixtures() {
    let report = common::replay::replay::<f64, _, _>(
        |case, probe, options| Some(ridders(|x| probe.f(x), case.a, case.b, options)),
        |case| 2 * common::replay::bisection_bound(case),
    );
    assert_eq!(report.rows, 204);
    assert!(report.evaluations < 9492);
    eprintln!("ridders f64: {report:?}; bisection total: 9492");
}

#[test]
fn ridders_replays_the_f32_fixtures() {
    let report = common::replay::replay::<f32, _, _>(
        |case, probe, options| Some(ridders(|x| probe.f(x), case.a, case.b, options)),
        |case| 2 * common::replay::bisection_bound(case),
    );
    assert_eq!(report.rows, 193);
    assert!(report.evaluations < 6156);
    eprintln!("ridders f32: {report:?}; bisection total: 6156");
}

#[test]
fn exact_zeros_and_reversed_bracket() {
    let o = Options::<f64>::default();
    let r = ridders(|x| x - 1.0, 5.0, 1.0, &o).unwrap();
    assert_eq!((r.root, r.stop, r.evaluations), (1.0, Stop::ExactZero, 1));
    let r = ridders(|x| x - 2.0, 0.0, 4.0, &o).unwrap();
    assert_eq!((r.root, r.stop, r.evaluations), (2.0, Stop::ExactZero, 3));
    let r = ridders(|x: f32| x * x - 2.0, 2.0, 0.0, &Options::default()).unwrap();
    assert!((r.root - core::f32::consts::SQRT_2).abs() <= 4.0 * f32::EPSILON);
}

#[test]
fn errors_and_evaluation_accounting() {
    let o = Options::<f64>::default();
    assert!(matches!(
        ridders(|x| x * x + 1.0, -1.0, 1.0, &o),
        Err(Error::NoSignChange { .. })
    ));
    for bad in [f64::NAN, f64::INFINITY] {
        assert!(matches!(
            ridders(|_| bad, -1.0, 1.0, &o),
            Err(Error::NonFiniteValue { x: -1.0, .. })
        ));
    }
    assert!(matches!(
        ridders(|x| 1.0 / (x - 0.5), -1.0, 2.0, &o),
        Err(Error::NonFiniteValue { x: 0.5, .. })
    ));
    assert!(matches!(
        ridders(|x| x, f64::NAN, 1.0, &o),
        Err(Error::InvalidInput { .. })
    ));
    let mut invalid = o;
    invalid.max_iter = 0;
    assert!(matches!(
        ridders(|x| x, -1.0, 1.0, &invalid),
        Err(Error::InvalidInput { .. })
    ));
    let mut short = o;
    short.max_iter = 1;
    let mut calls = 0;
    let result = ridders(
        |x| {
            calls += 1;
            x * x - 2.0
        },
        0.0,
        2.0,
        &short,
    );
    match result {
        Err(Error::IterationLimit {
            best,
            bracket,
            iterations,
            evaluations,
        }) => {
            assert_eq!(iterations, 1);
            assert_eq!(evaluations, calls);
            assert_eq!(evaluations, 4);
            assert!(bracket.0 <= best && best <= bracket.1);
            let (fa, fb) = (bracket.0 * bracket.0 - 2.0, bracket.1 * bracket.1 - 2.0);
            assert!((fa < 0.0 && fb > 0.0) || (fa > 0.0 && fb < 0.0));
        }
        other => panic!("expected iteration limit, got {other:?}"),
    }
}

#[test]
fn adjacent_floats_and_extreme_function_scales() {
    let mut o = Options::<f64>::default();
    o.xtol = 0.0;
    o.rtol = 0.0;
    let hi = Float::next_up(1.0_f64);
    let r = ridders(|x| if matches!(x, 1.0) { -1.0 } else { 1.0 }, 1.0, hi, &o).unwrap();
    assert_eq!((r.stop, r.evaluations), (Stop::NoProgress, 2));
    for scale in [1e-300, 1e300] {
        let r = ridders(|x| scale * (x * x - 2.0), 0.0, 2.0, &Options::default()).unwrap();
        assert!((r.root - core::f64::consts::SQRT_2).abs() < 1e-11);
    }
}

#[test]
fn correction_uses_the_exponential_fit_and_checks_function_values() {
    let mut o = Options::<f64>::default();
    o.max_iter = 1;
    let mut points = Vec::new();
    let result = ridders(
        |x| {
            points.push(x);
            x * x - 2.0
        },
        0.0,
        2.0,
        &o,
    );
    assert!(matches!(result, Err(Error::IterationLimit { .. })));
    assert_eq!(points.len(), 4);
    assert_eq!(points[2], 1.0);
    assert!((points[3] - (1.0 + 1.0 / <f64 as Float>::sqrt(5.0_f64))).abs() < f64::EPSILON);
    let result = ridders(
        |x| {
            if matches!(x, 0.0) || matches!(x, 1.0) || matches!(x, 2.0) {
                x * x - 2.0
            } else {
                f64::NAN
            }
        },
        0.0,
        2.0,
        &o,
    );
    assert!(
        matches!(result, Err(Error::NonFiniteValue { x, value }) if x.partial_cmp(&points[3]) == Some(core::cmp::Ordering::Equal) && value.is_nan())
    );
}

// Given derivative catalog rows, when Halley replays them, then O, X and P hold.
#[test]
fn derivative_probes_replay_the_fixture_routes() {
    let report = common::replay::replay::<f64, _, _>(
        |case, probe, options| {
            if !case.problem.family.has_derivatives() {
                return None;
            }
            let x0 = case.x0?;
            Some(ricemath_roots::halley(
                |x| probe.d2(x),
                case.a,
                case.b,
                x0,
                options,
            ))
        },
        |case| 2 * common::replay::bisection_bound(case) + 1,
    );
    assert!(report.rows > 0);
    assert!(report.skipped > 0);
}
