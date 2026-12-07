//! Bisection against every fixture row (routes O, X and P; see `tests/common/replay.rs`).

mod common;

use ricemath_roots::bisect;

#[test]
fn bisect_replays_the_f64_fixtures() {
    let report = common::replay::replay::<f64, _, _>(
        |case, probe, options| Some(bisect(|x| probe.f(x), case.a, case.b, options)),
        common::replay::bisection_bound,
    );
    assert_eq!(report.rows, 204);
    eprintln!("bisect f64: {report:?}");
}

#[test]
fn bisect_replays_the_f32_fixtures() {
    let report = common::replay::replay::<f32, _, _>(
        |case, probe, options| Some(bisect(|x| probe.f(x), case.a, case.b, options)),
        common::replay::bisection_bound,
    );
    assert_eq!(report.rows, 193);
    eprintln!("bisect f32: {report:?}");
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
