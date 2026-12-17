//! Expansion followed by bisection against the fixture routes O, X and P.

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

use ricemath_roots::{Error, Float, Options, bisect, bracket::expand_bracket};

const MAX_STEPS: u32 = 60;

fn replay<T: Float>(expected: usize, baseline: u64) {
    let mut expansion_evaluations = 0_u64;
    let report = common::replay::replay::<T, _, _>(
        |case, probe, options| {
            // Offset toward the farther end, leaving room to expand past the root.
            let root = T::from_f64(case.row.root);
            let left = root - case.a;
            let right = case.b - root;
            let d = left.min(right);
            if !d.is_finite() || d <= T::ZERO {
                return None;
            }
            let offset = d / T::from_u32(4);
            let c = if left < right {
                root + offset
            } else {
                root - offset
            };
            let halfwidth = d / T::from_u32(64);
            let a = c - halfwidth;
            let b = c + halfwidth;
            if a == b {
                return None;
            }
            let value = |x: T| T::from_f64(case.problem.f(x.to_f64()));
            let (fa, fb) = (value(a), value(b));
            if fa == T::ZERO
                || fb == T::ZERO
                || opp(fa, fb)
                || (a.to_f64() <= case.row.root && case.row.root <= b.to_f64())
            {
                return None;
            }
            let bracket = match expand_bracket(|x| probe.f(x), a, b, T::TWO, MAX_STEPS) {
                Ok(bracket) => bracket,
                Err(e) => return Some(Err(e)),
            };
            assert!(
                bracket.lo >= case.a && bracket.hi <= case.b,
                "{}: expanded bracket {:?} leaves [{:?}, {:?}]",
                case.row.id,
                bracket,
                case.a,
                case.b
            );
            assert!(bracket.evaluations <= 2 + 2 * MAX_STEPS, "{}", case.row.id);
            assert!(
                bracket.f_lo == T::ZERO
                    || bracket.f_hi == T::ZERO
                    || opp(bracket.f_lo, bracket.f_hi),
                "{}: P",
                case.row.id
            );
            assert_eq!(bracket.f_lo, value(bracket.lo), "{}: P", case.row.id);
            assert_eq!(bracket.f_hi, value(bracket.hi), "{}: P", case.row.id);
            assert!(
                bracket.lo.to_f64() <= case.row.root && case.row.root <= bracket.hi.to_f64(),
                "{}: O: bracket {:?} misses {}",
                case.row.id,
                bracket,
                case.row.root
            );
            expansion_evaluations += u64::from(bracket.evaluations);
            Some(
                bisect(|x| probe.f(x), bracket.lo, bracket.hi, options).map(|mut root| {
                    root.evaluations += bracket.evaluations;
                    root
                }),
            )
        },
        |case| 2 + 2 * MAX_STEPS + common::replay::bisection_bound(case),
    );
    assert_eq!(report.rows + report.skipped, expected);
    assert!(expansion_evaluations < baseline);
    eprintln!(
        "expansion {}: {report:?}; expansion evaluations {expansion_evaluations}; bisection baseline {baseline}",
        core::any::type_name::<T>()
    );
}

#[test]
fn expansion_replays_the_f64_fixtures() {
    replay::<f64>(204, 9492);
}

#[test]
fn expansion_replays_the_f32_fixtures() {
    replay::<f32>(193, 6156);
}

#[test]
fn fixed_centre_steps_and_reversed_ends() {
    let mut points = Vec::new();
    let bracket = expand_bracket(
        |x: f64| {
            points.push(x);
            x - 3.5
        },
        2.0,
        0.0,
        2.0,
        2,
    )
    .unwrap();
    assert_eq!(points, [0.0, 2.0, -1.0, 3.0, -3.0, 5.0]);
    assert_eq!(
        (
            bracket.lo,
            bracket.hi,
            bracket.f_lo,
            bracket.f_hi,
            bracket.evaluations
        ),
        (-3.0, 5.0, -6.5, 1.5, 6)
    );
    let b = expand_bracket(|x: f32| x - 3.5, 0.0, 2.0, 2.0, 2).unwrap();
    assert_eq!((b.lo, b.hi, b.evaluations), (-3.0, 5.0, 6));
}

#[test]
fn initial_sign_change_and_endpoint_zeros() {
    let b = expand_bracket(|x: f64| x, -1.0, 1.0, 2.0, 0).unwrap();
    assert_eq!((b.lo, b.hi, b.evaluations), (-1.0, 1.0, 2));
    for (a, b, calls) in [(0.0, 2.0, 1), (-2.0, 0.0, 2), (0.0, 0.0, 1)] {
        let result = expand_bracket(|x: f64| x, a, b, 2.0, 0).unwrap();
        assert_eq!(
            (result.lo, result.hi, result.f_lo, result.f_hi),
            (0.0, 0.0, 0.0, 0.0)
        );
        assert_eq!(result.evaluations, calls);
    }
    let b = expand_bracket(|x: f64| x - 3.0, 0.0, 2.0, 2.0, 1).unwrap();
    assert_eq!((b.lo, b.hi, b.evaluations), (-1.0, 3.0, 4));
}

#[test]
fn no_sign_change_reports_last_interval() {
    let mut calls = 0;
    let result = expand_bracket(
        |_: f64| {
            calls += 1;
            1.0
        },
        0.0,
        2.0,
        2.0,
        2,
    );
    assert_eq!(calls, 6);
    assert_eq!(
        result,
        Err(Error::NoSignChange {
            lo: -3.0,
            hi: 5.0,
            f_lo: 1.0,
            f_hi: 1.0
        })
    );
    assert!(matches!(
        expand_bracket(|_: f64| 1.0, 1.0, 1.0, 2.0, 0),
        Err(Error::NoSignChange { .. })
    ));
}

#[test]
fn invalid_input_does_not_evaluate() {
    for factor in [0.0, 1.0, -2.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            expand_bracket(
                |_: f64| panic!("invalid factor evaluated"),
                0.0,
                1.0,
                factor,
                2
            ),
            Err(Error::InvalidInput { .. })
        ));
    }
    for (a, b) in [
        (f64::NAN, 1.0),
        (0.0, f64::INFINITY),
        (f64::NEG_INFINITY, 1.0),
    ] {
        assert!(matches!(
            expand_bracket(|_: f64| panic!("invalid end evaluated"), a, b, 2.0, 2),
            Err(Error::InvalidInput { .. })
        ));
    }
}

#[test]
fn nonfinite_values_at_initial_and_expanded_ends() {
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            expand_bracket(|_: f64| value, 0.0, 2.0, 2.0, 1),
            Err(Error::NonFiniteValue { x: 0.0, .. })
        ));
    }
    for bad in [2.0_f64, -1.0, 3.0] {
        assert!(
            matches!(expand_bracket(|x: f64| if x.to_bits() == bad.to_bits() { f64::NAN } else { 1.0 }, 0.0, 2.0, 2.0, 1),
            Err(Error::NonFiniteValue { x, .. }) if x.to_bits() == bad.to_bits())
        );
    }
}

#[test]
fn downstream_bisection_iteration_limit() {
    let b = expand_bracket(|x: f64| x * x - 2.0, 1.0, 1.25, 2.0, 4).unwrap();
    let mut options = Options::default();
    options.max_iter = 1;
    assert!(matches!(
        bisect(|x: f64| x * x - 2.0, b.lo, b.hi, &options),
        Err(Error::IterationLimit { iterations: 1, .. })
    ));
}

fn opp<T: Float>(a: T, b: T) -> bool {
    (a < T::ZERO && b > T::ZERO) || (a > T::ZERO && b < T::ZERO)
}
