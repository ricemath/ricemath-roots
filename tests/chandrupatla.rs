//! Replay the three validation routes and exercise the solver contract.
mod common;

use ricemath_roots::chandrupatla::chandrupatla;
use ricemath_roots::{Error, Float, Options, Stop};

fn replay<T: Float>() -> common::replay::Report {
    common::replay::replay::<T, _, _>(
        |case, probe, options| Some(chandrupatla(|x| probe.f(x), case.a, case.b, options)),
        |case| 3 * common::replay::bisection_bound(case),
    )
}

#[test]
fn replays_the_f64_fixtures() {
    let report = replay::<f64>();
    assert_eq!(report.rows, 204);
    eprintln!("chandrupatla f64: {report:?}");
}

#[test]
fn replays_the_f32_fixtures() {
    let report = replay::<f32>();
    assert_eq!(report.rows, 193);
    eprintln!("chandrupatla f32: {report:?}");
}

#[test]
fn total_evaluations_beat_bisection() {
    assert!(replay::<f64>().evaluations < 9492);
    assert!(replay::<f32>().evaluations < 6156);
}

#[test]
fn reports_each_error() {
    let options = Options::<f64>::default();
    assert!(matches!(
        chandrupatla(|x| x * x + 1.0, -1.0, 1.0, &options),
        Err(Error::NoSignChange { .. })
    ));
    for value in [f64::NAN, f64::INFINITY] {
        assert!(matches!(
            chandrupatla(|_| value, -1.0, 1.0, &options),
            Err(Error::NonFiniteValue { x: -1.0, .. })
        ));
    }
    assert!(matches!(
        chandrupatla(|x| 1.0 / x, -1.0, 1.0, &options),
        Err(Error::NonFiniteValue { x: 0.0, .. })
    ));
    assert!(matches!(
        chandrupatla(|x| x, f64::NAN, 1.0, &options),
        Err(Error::InvalidInput { .. })
    ));
    let mut invalid = options;
    invalid.xtol = -1.0;
    assert!(matches!(
        chandrupatla(|x| x, -1.0, 1.0, &invalid),
        Err(Error::InvalidInput { .. })
    ));
    let mut short = options;
    short.max_iter = 1;
    match chandrupatla(|x| x * x - 2.0, 0.0, 2.0, &short) {
        Err(Error::IterationLimit {
            best,
            bracket,
            iterations,
            evaluations,
        }) => {
            assert_eq!((iterations, evaluations), (1, 3));
            assert_eq!(bracket, (1.0, 2.0));
            assert_eq!(best, 1.0);
        }
        other => panic!("expected iteration limit, got {other:?}"),
    }
}

#[test]
fn exact_zeros_and_reversed_bracket() {
    let options = Options::<f64>::default();
    for (a, b, expected_calls) in [(1.0, 5.0, 1), (-2.0, 1.0, 2), (5.0, 1.0, 1)] {
        let root = chandrupatla(|x| x - 1.0, a, b, &options).unwrap();
        assert_eq!(
            (root.root, root.stop, root.evaluations),
            (1.0, Stop::ExactZero, expected_calls)
        );
    }
    let root = chandrupatla(|x| x - 2.0, 4.0, 0.0, &options).unwrap();
    assert_eq!(
        (root.root, root.stop, root.evaluations),
        (2.0, Stop::ExactZero, 3)
    );
}

#[test]
fn zero_tolerances_reach_neighboring_floats() {
    let mut options = Options::<f64>::default();
    options.xtol = 0.0;
    options.rtol = 0.0;
    options.max_iter = 2000;
    let root = chandrupatla(|x| x * x - 2.0, 1.0, 2.0, &options).unwrap();
    assert_eq!(root.stop, Stop::NoProgress);
    assert_eq!(root.bracket.1, Float::next_up(root.bracket.0));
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
