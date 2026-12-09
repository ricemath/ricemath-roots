//! Checks of the fixture reader of `tests/common/replay.rs` as the C library package compiles
//! it (see `docs/mutants/capi-7-replay.md`).
//!
//! `read_fixture` joins its name to `capi/tests/fixtures/`, which does not exist. An absolute
//! name replaces that prefix, so these tests give the path of a generated fixture file of the
//! core crate and check the rows against the problem catalog.
#[path = "../../tests/common/mod.rs"]
mod common;

use common::replay::{Case, Probe, Report, Row, bisection_bound, read_fixture, replay};
use common::{Family, catalog};
use ricemath_roots::{Error, Float, Options, Root};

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
const _: Bound = bisection_bound::<f64>;
const _: fn(Family) -> bool = Family::has_derivatives;
const _: for<'a, 'b> fn(&'a Case<'b, f64>) -> &'a Row = |c| c.row;
const _: for<'a, 'b> fn(&'a Case<'b, f64>) -> Option<f64> = |c| c.x0;
const _: for<'a, 'b> fn(&'a Probe<'b, f64>, f64) -> f64 = |p, x| p.f(x);
const _: for<'a, 'b> fn(&'a Probe<'b, f64>, f64) -> (f64, f64) = |p, x| p.d1(x);
const _: for<'a, 'b> fn(&'a Probe<'b, f64>, f64) -> (f64, f64, f64) = |p, x| p.d2(x);
const _: for<'a, 'b> fn(&'a Probe<'b, f64>) -> u32 = |p| p.calls();
const _: fn(&Report) -> (usize, usize, u64, u32) =
    |r| (r.rows, r.skipped, r.evaluations, r.max_evaluations.0);

/// Reads a fixture file of the core crate and compares each row with the catalog in `T`.
fn rows_match_the_catalog<T: Float>(file: &str) {
    let path = format!("{}/../tests/fixtures/{file}", env!("CARGO_MANIFEST_DIR"));
    let rows = read_fixture(&path);
    let problems = catalog();
    // The f32 file leaves out some problems of the catalog; the f64 file has every one.
    if T::MANTISSA_DIGITS == 53 {
        assert_eq!(rows.len(), problems.len(), "{file}: row count");
    }
    assert!(!rows.is_empty(), "{file}: no rows");
    let round = |v: f64| T::from_f64(v).to_f64();
    for row in &rows {
        let id = &row.id;
        let found = problems.iter().find(|p| p.id == row.id);
        assert!(found.is_some(), "{file}: {id} is not in the catalog");
        let Some(problem) = found else {
            continue;
        };
        assert_eq!(row.family, problem.family.name(), "{id}");
        assert_eq!(row.params, problem.params, "{id}: params");
        assert_eq!(row.a.to_bits(), round(problem.a).to_bits(), "{id}: a");
        assert_eq!(row.b.to_bits(), round(problem.b).to_bits(), "{id}: b");
        assert_eq!(row.x0, problem.x0.map(round), "{id}: x0");
        let inside = |v: f64| row.a.min(row.b) <= v && v <= row.a.max(row.b);
        assert!(inside(row.root), "{id}: root {}", row.root);
        for y in [row.x_brentq, row.x_toms748].into_iter().flatten() {
            assert!(inside(y), "{id}: scipy value {y}");
        }
        assert!(row.halfwidth.is_finite() && row.halfwidth >= 0.0, "{id}");
    }
    // Both kinds of optional and list fields occur, so the checks above are not vacuous.
    assert!(rows.iter().any(|r| r.x0.is_some()), "{file}: no x0");
    assert!(rows.iter().any(|r| r.x0.is_none()), "{file}: every x0");
    assert!(rows.iter().any(|r| r.params.is_empty()), "{file}");
    assert!(rows.iter().any(|r| !r.params.is_empty()), "{file}");
}

#[test]
fn the_f64_fixture_rows_match_the_catalog() {
    rows_match_the_catalog::<f64>("problems.tsv");
}

#[test]
fn the_f32_fixture_rows_match_the_catalog() {
    rows_match_the_catalog::<f32>("problems_f32.tsv");
}
