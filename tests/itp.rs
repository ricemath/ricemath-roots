//! ITP against every fixture row through routes O, X and P.

mod common;

use ricemath_roots::{Error, Options, Stop, itp::itp};

#[test]
fn itp_replays_the_f64_fixtures() {
    let report = common::replay::replay::<f64, _, _>(
        |case, probe, options| Some(itp(|x| probe.f(x), case.a, case.b, options)),
        |case| common::replay::bisection_bound(case) + 1,
    );
    assert_eq!(report.rows, 204);
    assert!(report.evaluations < 9492);
    eprintln!("itp f64: {report:?}; bisection total: 9492");
}

#[test]
fn itp_replays_the_f32_fixtures() {
    let report = common::replay::replay::<f32, _, _>(
        |case, probe, options| Some(itp(|x| probe.f(x), case.a, case.b, options)),
        |case| common::replay::bisection_bound(case) + 1,
    );
    assert_eq!(report.rows, 193);
    assert!(report.evaluations < 6156);
    eprintln!("itp f32: {report:?}; bisection total: 6156");
}

#[test]
fn errors() {
    let mut options = Options::<f64>::default();
    assert!(matches!(
        itp(|x| x * x + 1.0, -1.0, 1.0, &options),
        Err(Error::NoSignChange { .. })
    ));
    assert!(matches!(
        itp(|_| f64::NAN, -1.0, 1.0, &options),
        Err(Error::NonFiniteValue { x: -1.0, .. })
    ));
    assert!(matches!(
        itp(|x| 1.0 / x, -1.0, 1.0, &options),
        Err(Error::NonFiniteValue { x: 0.0, .. })
    ));
    assert!(matches!(
        itp(|x| x, f64::INFINITY, 1.0, &options),
        Err(Error::InvalidInput { .. })
    ));
    options.xtol = -1.0;
    assert!(matches!(
        itp(|x| x, -1.0, 1.0, &options),
        Err(Error::InvalidInput { .. })
    ));
    options = Options::default();
    options.max_iter = 1;
    match itp(|x| x * x - 2.0, 0.0, 2.0, &options) {
        Err(Error::IterationLimit {
            iterations,
            evaluations,
            best,
            bracket,
        }) => {
            assert_eq!((iterations, evaluations), (1, 3));
            assert!(bracket.0 <= best && best <= bracket.1);
            assert!(bracket.0 * bracket.0 < 2.0 && bracket.1 * bracket.1 > 2.0);
        }
        other => panic!("expected iteration limit, got {other:?}"),
    }
}

#[test]
fn reversed_bracket_and_exact_zeros() {
    let options = Options::<f32>::default();
    let r = itp(|x| x * x - 2.0, 2.0, 0.0, &options).unwrap();
    assert!((r.root - core::f32::consts::SQRT_2).abs() <= options.tolerance(r.root));
    for (a, b, evaluations) in [(1.0, 5.0, 1), (0.0, 1.0, 2), (0.0, 2.0, 3)] {
        let r = itp(|x| x - 1.0, a, b, &Options::<f64>::default()).unwrap();
        assert_eq!(
            (r.root, r.stop, r.evaluations),
            (1.0, Stop::ExactZero, evaluations)
        );
    }
}

#[test]
fn zero_tolerances_reach_neighbouring_floats() {
    let mut options = Options::<f64>::default();
    options.xtol = 0.0;
    options.rtol = 0.0;
    options.max_iter = 2000;
    let r = itp(|x| if x * x < 2.0 { -1.0 } else { 1.0 }, 1.0, 2.0, &options).unwrap();
    assert_eq!(r.stop, Stop::NoProgress);
    assert_eq!(ricemath_roots::Float::next_up(r.bracket.0), r.bracket.1);
}

#[test]
fn extreme_brackets_values_and_subnormal_tolerance() {
    let mut options = Options::<f64>::default();
    options.max_iter = 2200;
    options.rtol = 0.0;
    let r = itp(
        |x| if x < 1.0 { -f64::MAX } else { f64::MAX },
        -f64::MAX,
        f64::MAX,
        &options,
    )
    .unwrap();
    assert!(r.bracket.0 < 1.0 && r.bracket.1 >= 1.0);
    assert!(options.converged(r.bracket.0, r.bracket.1, r.root));
    options.xtol = f64::from_bits(1);
    let r = itp(|x| if x < 0.0 { -1.0 } else { 1.0 }, -1.0, 1.0, &options).unwrap();
    assert_eq!(r.stop, Stop::Tolerance);
    assert_eq!(r.bracket, (-f64::from_bits(1), 0.0));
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
