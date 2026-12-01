//! Bisection against every fixture row (routes O, X and P; see `tests/common/replay.rs`).

#[expect(dead_code, reason = "lint standard v1 baseline: refactory clears it")]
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
