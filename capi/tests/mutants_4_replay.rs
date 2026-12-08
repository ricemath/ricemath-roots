//! Checks of the shared replay helper (`tests/common/replay.rs`) as the C library package
//! compiles it.
//!
//! In this package `CARGO_MANIFEST_DIR` is `capi/`, so `read_fixture` looks for
//! `capi/tests/fixtures/`, which does not exist, and `replay` stops at the first assertion of
//! `read_fixture`. The tests check that stop (with the file of each float type) and the
//! evaluation bound `bisection_bound`, which needs no fixture.
#[path = "../../tests/common/mod.rs"]
mod common;

use common::replay::{Case, Probe, Report, Row, bisection_bound, replay};
use common::{Family, Problem};
use ricemath_roots::{Error, Float, Options, Root, bisect};

/// The solver closure type of `replay` for f64.
type Solver = for<'a, 'b, 'c, 'd> fn(
    &'a Case<'b, f64>,
    &'c Probe<'d, f64>,
    &Options<f64>,
) -> Option<Result<Root<f64>, Error<f64>>>;

/// The evaluation bound type of `replay` for f64.
type Bound = for<'a, 'b> fn(&'a Case<'b, f64>) -> u32;

// The shared module also serves the solver tests; these references keep the helpers that
// this file does not call live, so no lint exception is needed.
const _: fn(Solver, Bound) -> Report = replay::<f64, Solver, Bound>;
const _: fn(Family) -> bool = Family::has_derivatives;
const _: for<'a, 'b> fn(&'a Case<'b, f64>) -> Option<f64> = |c| c.x0;
const _: for<'a, 'b> fn(&'a Probe<'b, f64>, f64) -> f64 = |p, x| p.f(x);
const _: for<'a, 'b> fn(&'a Probe<'b, f64>, f64) -> (f64, f64) = |p, x| p.d1(x);
const _: for<'a, 'b> fn(&'a Probe<'b, f64>, f64) -> (f64, f64, f64) = |p, x| p.d2(x);
const _: for<'a, 'b> fn(&'a Probe<'b, f64>) -> u32 = |p| p.calls();
const _: fn(&Report) -> (usize, usize, u64, u32) =
    |r| (r.rows, r.skipped, r.evaluations, r.max_evaluations.0);

/// A row for a case built by hand (only `bisection_bound` reads the case, not the row).
fn row(problem: &Problem) -> Row {
    Row {
        id: problem.id.clone(),
        family: problem.family.name().to_string(),
        params: problem.params.clone(),
        a: problem.a,
        b: problem.b,
        x0: problem.x0,
        root: f64::NAN,
        x_brentq: None,
        x_toms748: None,
        halfwidth: 0.0,
    }
}

/// `bisection_bound` of the bracket `[a, b]` in the float type `T`.
fn bound<T: Float>(a: f64, b: f64) -> u32 {
    let problems = common::catalog();
    let first = problems.first();
    assert!(first.is_some(), "empty catalog");
    let Some(problem) = first else {
        return 0;
    };
    let row = row(problem);
    let case = Case {
        row: &row,
        problem,
        a: T::from_f64(a),
        b: T::from_f64(b),
        x0: None,
    };
    bisection_bound(&case)
}

/// The bound is `2 + k` for a bracket of width `xtol * 2^k`, in both orders and away from 0.
fn exact_powers<T: Float>() {
    let xtol = Options::<T>::default().xtol.to_f64();
    for k in [0_i32, 1, 3, 10, 30] {
        let w = xtol * 2f64.powi(k);
        let expected = 2 + k.unsigned_abs();
        // Width w starting at w: b + a = 3w, b / a = 2, so a changed `-` gives another bound.
        assert_eq!(bound::<T>(w, 2.0 * w), expected, "k = {k}, [w, 2w]");
        assert_eq!(bound::<T>(2.0 * w, w), expected, "k = {k}, [2w, w]");
        assert_eq!(bound::<T>(-w, 0.0), expected, "k = {k}, [-w, 0]");
    }
}

#[test]
fn bisection_bound_is_two_plus_k_at_powers_of_two_of_xtol_f64() {
    exact_powers::<f64>();
}

#[test]
fn bisection_bound_is_two_plus_k_at_powers_of_two_of_xtol_f32() {
    exact_powers::<f32>();
}

#[test]
fn bisection_bound_rounds_a_fraction_of_a_step_up() {
    let xtol = Options::<f64>::default().xtol;
    // 2^10 * 1.5 steps of xtol: log2 is between 10 and 11, so 11 halvings.
    assert_eq!(bound::<f64>(0.0, xtol * 1536.0), 13);
    // 1025 steps, just above 2^10: still 11 halvings.
    assert_eq!(bound::<f64>(0.0, xtol * 1025.0), 13);
}

#[test]
fn bisection_bound_is_two_for_an_empty_or_tiny_bracket() {
    let xtol = Options::<f64>::default().xtol;
    assert_eq!(bound::<f64>(1.0, 1.0), 2);
    assert_eq!(bound::<f64>(0.0, xtol / 8.0), 2);
    assert_eq!(bound::<f64>(f64::NAN, 1.0), 2);
}

#[test]
fn bisection_bound_holds_for_the_core_bisect_on_every_catalog_problem() {
    let options = Options::<f64>::default();
    let problems = common::catalog();
    assert!(problems.len() > 200);
    let mut checked = 0_u32;
    for problem in &problems {
        let row = row(problem);
        let case = Case {
            row: &row,
            problem,
            a: problem.a,
            b: problem.b,
            x0: None,
        };
        let limit = bisection_bound(&case);
        if let Ok(root) = bisect(|x| problem.f(x), problem.a, problem.b, &options) {
            assert!(
                root.evaluations <= limit,
                "{}: {} evaluations > bound {limit}",
                problem.id,
                root.evaluations
            );
            // The bound counts at most one more halving than bisection needs, plus 2 ends.
            assert!(
                limit <= root.evaluations + 2 || root.stop != ricemath_roots::Stop::Tolerance,
                "{}: bound {limit} too wide for {} evaluations",
                problem.id,
                root.evaluations
            );
            checked += 1;
        }
    }
    assert!(checked > 100, "only {checked} problems solved");
}

/// Runs `replay` for `T` with a solver that must never be called, and returns the panic text.
fn replay_panic<T: Float>() -> String {
    let called = core::cell::Cell::new(false);
    let run = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| {
        replay::<T, _, _>(
            |_, _, _| {
                called.set(true);
                None
            },
            |_| 0,
        )
    }));
    assert!(!called.get(), "the solver ran without a fixture file");
    assert!(run.is_err(), "replay returned without a fixture file");
    let Err(payload) = run else {
        return String::new();
    };
    payload
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| payload.downcast_ref::<&str>().map(|s| (*s).to_string()))
        .unwrap_or_default()
}

#[test]
fn replay_stops_at_the_missing_f64_fixture_file() {
    let text = replay_panic::<f64>();
    let tail = ["tests", "fixtures", "problems.tsv: Err("].join(std::path::MAIN_SEPARATOR_STR);
    assert!(text.contains(&tail), "{text}");
    assert!(!text.contains("every row was skipped"), "{text}");
}

#[test]
fn replay_stops_at_the_missing_f32_fixture_file() {
    let text = replay_panic::<f32>();
    let tail = ["tests", "fixtures", "problems_f32.tsv: Err("].join(std::path::MAIN_SEPARATOR_STR);
    assert!(text.contains(&tail), "{text}");
    assert!(!text.contains("every row was skipped"), "{text}");
}
