//! TOMS 748 fixture replay (routes O, X and P) and boundary behavior.

mod common;

use ricemath_roots::toms748::toms748;
use ricemath_roots::{Error, Float, Options, Stop};

fn replay<T: Float>() -> common::replay::Report {
    common::replay::replay::<T, _, _>(
        |case, probe, options| Some(toms748(|x| probe.f(x), case.a, case.b, options)),
        |case| 3 * common::replay::bisection_bound(case),
    )
}

#[test]
fn toms748_replays_the_f64_fixtures() {
    let report = replay::<f64>();
    assert_eq!(report.rows, 204);
    assert_eq!(report.skipped, 0);
    assert!(report.evaluations < 9492);
    eprintln!("toms748 f64: {report:?}; bisection: 9492");
}

#[test]
fn toms748_replays_the_f32_fixtures() {
    let report = replay::<f32>();
    assert_eq!(report.rows, 193);
    assert_eq!(report.skipped, 0);
    assert!(report.evaluations < 6156);
    eprintln!("toms748 f32: {report:?}; bisection: 6156");
}

#[test]
fn errors_and_evaluation_counts() {
    let o = Options::<f64>::default();
    assert!(matches!(
        toms748(|x| x * x + 1.0, -1.0, 1.0, &o),
        Err(Error::NoSignChange { .. })
    ));
    for bad in [f64::NAN, f64::INFINITY] {
        assert!(matches!(
            toms748(|_| bad, 0.0, 1.0, &o),
            Err(Error::NonFiniteValue { x: 0.0, .. })
        ));
        assert!(matches!(
            toms748(|x| x, bad, 1.0, &o),
            Err(Error::InvalidInput { .. })
        ));
    }
    assert!(matches!(
        toms748(|x| 1.0 / (x - 0.5), 0.0, 1.0, &o),
        Err(Error::NonFiniteValue { x: 0.5, .. })
    ));
    let mut invalid = o;
    invalid.xtol = -1.0;
    assert!(matches!(
        toms748(|x| x, 0.0, 1.0, &invalid),
        Err(Error::InvalidInput { .. })
    ));
    let mut short = o;
    short.max_iter = 1;
    let mut calls = 0;
    let result = toms748(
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
            iterations,
            evaluations,
            best,
            bracket,
        }) => {
            assert_eq!(iterations, 1);
            assert_eq!(evaluations, calls);
            assert!(bracket.0 <= best && best <= bracket.1);
            assert!(bracket.0 * bracket.0 <= 2.0 && bracket.1 * bracket.1 >= 2.0);
        }
        other => panic!("expected iteration limit, got {other:?}"),
    }
}

#[test]
fn endpoints_reversal_and_adjacent_floats() {
    let o = Options::<f64>::default();
    for (a, b, calls) in [(1.0, 3.0, 1), (-1.0, 1.0, 2)] {
        let r = toms748(|x| x - 1.0, a, b, &o).unwrap();
        assert_eq!(
            (r.root, r.stop, r.evaluations),
            (1.0, Stop::ExactZero, calls)
        );
    }
    let r = toms748(|x: f32| x * x - 2.0, 2.0, 0.0, &Options::default()).unwrap();
    assert!((r.root - core::f32::consts::SQRT_2).abs() <= 4.0 * f32::EPSILON);
    let mut strict = o;
    strict.xtol = 0.0;
    strict.rtol = 0.0;
    let r = toms748(|x| x * x - 2.0, 1.0, 2.0, &strict).unwrap();
    assert_eq!(r.stop, Stop::NoProgress);
    assert_eq!(r.bracket.1, Float::next_up(r.bracket.0));
}

#[test]
fn extreme_scales_and_repeated_values() {
    let o = Options::<f64>::default();
    for scale in [1e-300, 1.0, 1e300] {
        let r = toms748(|x| scale * (x * x - 2.0), 0.0, 2.0, &o).unwrap();
        assert!((r.root - core::f64::consts::SQRT_2).abs() <= o.tolerance(r.root));
    }
    let r = toms748(|x| if x < 0.3 { -1.0 } else { 1.0 }, 0.0, 1.0, &o).unwrap();
    assert!(r.bracket.0 <= 0.3 && 0.3 <= r.bracket.1);
    assert!(o.converged(r.bracket.0, r.bracket.1, r.root));
    let r = toms748(|x| x, -f64::MAX, f64::MAX, &o).unwrap();
    assert_eq!((r.root, r.stop), (0.0, Stop::ExactZero));
}

// Given derivative probes, when TOMS 748 replays them, then O, X, P and call counts hold.
#[test]
fn derivative_probes_preserve_function_values_and_evaluation_counts() {
    let report = common::replay::replay::<f64, _, _>(
        |case, probe, options| {
            if !case.problem.family.has_derivatives() {
                return None;
            }
            assert!(case.x0.is_some(), "derivative row has a starting point");
            Some(toms748(|x| probe.d2(x).0, case.a, case.b, options))
        },
        |case| 3 * common::replay::bisection_bound(case),
    );
    assert_eq!(report.rows, 157);
    assert_eq!(report.skipped, 47);
}
