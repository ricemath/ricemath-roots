//! Brent against the fixture routes O, X and P, plus API edge cases.

mod common;

// The shared catalog and replay helpers serve every test file. Naming the items that this
// file does not call keeps them in use here without a lint suppression.
const _: () = {
    use common::replay::{Case, Probe};
    let _ = common::Family::has_derivatives;
    let _ = Probe::<f64>::d1;
    let _ = Probe::<f64>::d2;
    let _ = |case: &Case<'_, f64>| case.x0;
};

use ricemath_roots::{Error, Float, Options, Stop, brent::brent};

#[test]
fn brent_replays_the_f64_fixtures() {
    // Given all f64 rows, when replayed, then all routes and the evaluation budget pass.
    let report = common::replay::replay::<f64, _, _>(
        |case, probe, options| Some(brent(|x| probe.f(x), case.a, case.b, options)),
        |case| 3 * common::replay::bisection_bound(case),
    );
    assert_eq!(report.rows, 204);
    assert!(report.evaluations < 9492);
    eprintln!("brent f64: {report:?}; bisection total: 9492");
}

#[test]
fn brent_replays_the_f32_fixtures() {
    // Given all f32 rows, when replayed, then all routes and the evaluation budget pass.
    let report = common::replay::replay::<f32, _, _>(
        |case, probe, options| Some(brent(|x| probe.f(x), case.a, case.b, options)),
        |case| 3 * common::replay::bisection_bound(case),
    );
    assert_eq!(report.rows, 193);
    assert!(report.evaluations < 6156);
    eprintln!("brent f32: {report:?}; bisection total: 6156");
}

#[test]
fn rejects_invalid_inputs_before_evaluation() {
    // Given invalid arguments, when called, then the closure is never evaluated.
    let o = Options::<f64>::default();
    for end in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            brent(|_| panic!("invalid endpoint evaluated"), end, 1.0, &o),
            Err(Error::InvalidInput { .. })
        ));
    }
    for field in 0..3 {
        let mut bad = o;
        match field {
            0 => bad.xtol = -1.0,
            1 => bad.rtol = f64::NAN,
            _ => bad.max_iter = 0,
        }
        assert!(matches!(
            brent(|_| panic!("invalid options evaluated"), 0.0, 1.0, &bad),
            Err(Error::InvalidInput { .. })
        ));
    }
}

#[test]
fn reports_sign_and_nonfinite_errors() {
    // Given invalid function values, when evaluated, then the matching error is returned.
    let o = Options::<f64>::default();
    assert!(matches!(
        brent(|x| x * x + 1.0, 1.0, -1.0, &o),
        Err(Error::NoSignChange {
            lo: -1.0,
            hi: 1.0,
            ..
        })
    ));
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            brent(|_| value, -1.0, 1.0, &o),
            Err(Error::NonFiniteValue { x: -1.0, .. })
        ));
        assert!(matches!(
            brent(
                |x: f64| {
                    if x.to_bits() == (-1.0f64).to_bits() || x.to_bits() == 1.0f64.to_bits() {
                        x
                    } else {
                        value
                    }
                },
                -1.0,
                1.0,
                &o
            ),
            Err(Error::NonFiniteValue { x: 0.0, .. })
        ));
    }
}

#[test]
fn reports_iteration_limit_with_counts_and_bracket() {
    // Given one allowed iteration, when convergence needs more, then counts are exact.
    let mut o = Options::<f64>::default();
    o.max_iter = 1;
    match brent(|x| x * x - 2.0, 0.0, 2.0, &o) {
        Err(Error::IterationLimit {
            best,
            bracket,
            iterations,
            evaluations,
        }) => {
            assert_eq!((iterations, evaluations), (1, 3));
            assert!(bracket.0 <= best && best <= bracket.1);
            assert!((bracket.0 * bracket.0 - 2.0) * (bracket.1 * bracket.1 - 2.0) < 0.0);
        }
        other => panic!("expected iteration limit, got {other:?}"),
    }
}

#[test]
fn handles_reversed_brackets_and_exact_zeros() {
    // Given reversed ends or a zero, when solved, then the result and counts agree.
    let o = Options::<f64>::default();
    for (a, b, expected_calls) in [(1.0, 5.0, 1), (-2.0, 1.0, 2), (5.0, 1.0, 1)] {
        let r = brent(|x| x - 1.0, a, b, &o).unwrap();
        assert_eq!(
            (r.root, r.value, r.stop, r.evaluations),
            (1.0, 0.0, Stop::ExactZero, expected_calls)
        );
    }
    let r = brent(|x| x - 1.0, 0.0, 2.0, &o).unwrap();
    assert_eq!((r.root, r.stop, r.evaluations), (1.0, Stop::ExactZero, 3));
    let r = brent(|x: f32| x * x - 2.0, 2.0, 0.0, &Options::default()).unwrap();
    assert!((r.root - core::f32::consts::SQRT_2).abs() <= 4.0 * f32::EPSILON);
}

#[test]
fn zero_tolerances_stop_at_adjacent_floats() {
    // Given zero tolerances, when no exact zero exists, then only adjacent ends stop progress.
    let mut o = Options::<f64>::default();
    o.xtol = 0.0;
    o.rtol = 0.0;
    o.max_iter = 2000;
    let r = brent(|x| x * x - 2.0, 1.0, 2.0, &o).unwrap();
    assert_eq!(r.stop, Stop::NoProgress);
    assert_eq!(r.bracket.1, Float::next_up(r.bracket.0));
    assert_eq!(r.evaluations, r.iterations + 2);
}

#[test]
fn handles_extreme_brackets_and_subnormal_spacing() {
    // Given extreme finite ends, when interpolation overflows, then bisection stays finite.
    let o = Options::<f64>::default();
    let r = brent(|x| x / f64::MAX - 0.25, -f64::MAX, f64::MAX, &o).unwrap();
    assert!(r.root.is_finite());
    assert!((r.root / f64::MAX - 0.25).abs() <= f64::EPSILON);
    assert_eq!(r.value, r.root / f64::MAX - 0.25);

    // Given subnormal spacing and zero tolerances, when bisected, then adjacency is detected.
    let mut o = o;
    o.xtol = 0.0;
    o.rtol = 0.0;
    let tiny = f64::from_bits(1);
    let r = brent(|x| if x == 0.0 { -1.0 } else { 1.0 }, 0.0, 2.0 * tiny, &o).unwrap();
    assert_eq!(r.stop, Stop::NoProgress);
    assert_eq!(r.bracket, (0.0, tiny));
    assert_eq!((r.iterations, r.evaluations), (1, 3));
}
