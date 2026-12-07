//! The replay helper rejects wrong results: each test gives it a broken solver and expects
//! the panic with the list of failed rows.

mod common;

use common::replay::{bisection_bound, replay};
use ricemath_roots::bisect;

#[test]
#[should_panic(expected = "failed rows")]
fn a_wrong_evaluation_count_fails() {
    replay::<f64, _, _>(
        |case, probe, options| {
            Some(
                bisect(|x| probe.f(x), case.a, case.b, options).map(|mut r| {
                    r.evaluations += 1;
                    r
                }),
            )
        },
        |case| bisection_bound(case) + 1,
    );
}

#[test]
#[should_panic(expected = "failed rows")]
fn too_many_evaluations_fail() {
    replay::<f64, _, _>(
        |case, probe, options| Some(bisect(|x| probe.f(x), case.a, case.b, options)),
        |_| 3,
    );
}

#[test]
#[should_panic(expected = "failed rows")]
fn a_root_outside_the_bracket_fails() {
    replay::<f32, _, _>(
        |case, probe, options| {
            Some(
                bisect(|x| probe.f(x), case.a, case.b, options).map(|mut r| {
                    r.root = r.bracket.1 + 1.0;
                    r
                }),
            )
        },
        bisection_bound,
    );
}

#[test]
#[should_panic(expected = "failed rows")]
fn a_loose_tolerance_fails() {
    replay::<f64, _, _>(
        |case, probe, options| {
            let mut loose = *options;
            loose.xtol = 1e-6;
            Some(bisect(|x| probe.f(x), case.a, case.b, &loose))
        },
        bisection_bound,
    );
}

// Given derivative probes, when the solver overcounts calls, then replay rejects it.
#[test]
#[should_panic(expected = "failed rows")]
fn a_wrong_derivative_evaluation_count_fails() {
    replay::<f64, _, _>(
        |case, probe, options| {
            if !case.problem.family.has_derivatives() {
                return None;
            }
            assert!(case.x0.is_some(), "derivative row has a starting point");
            Some(
                bisect(|x| probe.d2(x).0, case.a, case.b, options).map(|mut r| {
                    r.evaluations += 1;
                    r
                }),
            )
        },
        |case| bisection_bound(case) + 1,
    );
}
