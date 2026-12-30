//! Checks of the shared test catalog itself: it matches the fixture files, and its
//! derivatives match finite differences of its functions.
//!
//! These checks use the committed base fixtures for the fixed 204-problem catalog
//! (PLAN R8). Oracle `--density` output belongs in a separate directory, as described
//! in tools/oracle/README.md: its extra IDs are outside this catalog contract.

mod common;

use common::catalog;
use common::replay::read_fixture;

#[test]
fn catalog_ids_match_the_f64_fixture() {
    // Keep exact equality: a stress ID such as original.01.00.dense1 is an extra
    // problem, not a numerical tolerance failure or a missing base-catalog row.
    let ids: Vec<String> = catalog().into_iter().map(|p| p.id).collect();
    let rows: Vec<String> = read_fixture("problems.tsv")
        .into_iter()
        .map(|r| r.id)
        .collect();
    assert_eq!(ids, rows);
}

#[test]
fn f32_fixture_is_a_subset_of_the_catalog() {
    // The subset accounts for the f32 exclusions in PLAN R9. Dense stress rows
    // are outside the base catalog in both precisions.
    let ids: Vec<String> = catalog().into_iter().map(|p| p.id).collect();
    let rows = read_fixture("problems_f32.tsv");
    assert_ne!(rows, <[common::replay::Row; 0]>::default());
    for r in rows {
        assert!(ids.contains(&r.id), "{} is not in the catalog", r.id);
    }
}

#[test]
fn every_bracket_has_a_sign_change_in_f64() {
    for p in catalog() {
        let (fa, fb) = (p.f(p.a), p.f(p.b));
        assert!(fa * fb <= 0.0, "{}: f(a) = {fa}, f(b) = {fb}", p.id);
        if let Some(x0) = p.x0 {
            assert!(p.a <= x0 && x0 <= p.b, "{}: x0 outside the bracket", p.id);
        }
    }
}

#[test]
fn derivatives_match_central_differences() {
    let mut checked = 0;
    for p in catalog().into_iter().filter(|p| p.family.has_derivatives()) {
        for t in [0.3, 0.5, 0.7] {
            let x = p.a + t * (p.b - p.a);
            let h = 1e-6 * x.abs().max(1.0);
            let fd1 = (p.f(x + h) - p.f(x - h)) / (2.0 * h);
            let fd2 = (p.d1(x + h).unwrap() - p.d1(x - h).unwrap()) / (2.0 * h);
            let (d1, d2) = (p.d1(x).unwrap(), p.d2(x).unwrap());
            let close = |a: f64, b: f64| (a - b).abs() <= 1e-5 * b.abs().max(1.0);
            assert!(
                close(fd1, d1),
                "{} at {x}: f' = {d1}, difference {fd1}",
                p.id
            );
            assert!(
                close(fd2, d2),
                "{} at {x}: f'' = {d2}, difference {fd2}",
                p.id
            );
            checked += 1;
        }
    }
    assert!(checked > 400);
}

// The test of tools/check_fixtures.py (python3) is in tests/catalog_fixture_gate.rs.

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
