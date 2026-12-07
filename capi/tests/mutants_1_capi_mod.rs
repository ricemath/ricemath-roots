//! Checks of the shared test catalog (`tests/common/mod.rs`) as the C library tests use it.
//!
//! The other C library tests compare the C result with the core result for the same catalog
//! function, so a fault in the catalog function hides in both. These tests check the catalog
//! against the oracle fixture (route O, made by `tools/oracle`), which shares no code with
//! the catalog, and the exported catalog callback against the catalog.
#[path = "../../tests/common/mod.rs"]
mod common;

use common::{Family, Problem};
use common::replay::{Case, Probe, Report, bisection_bound, replay};
use ricemath_roots::{Error, Options, Root};

/// The solver closure type of `replay` for f64.
type Solver = for<'a, 'b, 'c, 'd> fn(
    &'a Case<'b, f64>,
    &'c Probe<'d, f64>,
    &Options<f64>,
) -> Option<Result<Root<f64>, Error<f64>>>;

/// The evaluation bound type of `replay` for f64.
type Bound = for<'a, 'b> fn(&'a Case<'b, f64>) -> u32;

// The shared catalog module also serves the solver tests; this file uses only the catalog.
// These references keep the other shared helpers live, so no lint exception is needed.
const _: fn(Solver, Bound) -> Report = replay::<f64, Solver, Bound>;
const _: Bound = bisection_bound::<f64>;
const _: fn(Family) -> bool = Family::has_derivatives;
const _: fn(&Problem, f64) -> Option<f64> = Problem::d1;
const _: fn(&Problem, f64) -> Option<f64> = Problem::d2;
const _: for<'a, 'b> fn(&'a Case<'b, f64>) -> Option<f64> = |c| c.x0;
const _: for<'a, 'b> fn(&'a Probe<'b, f64>, f64) -> f64 = |p, x| p.f(x);
const _: for<'a, 'b> fn(&'a Probe<'b, f64>, f64) -> (f64, f64) = |p, x| p.d1(x);
const _: for<'a, 'b> fn(&'a Probe<'b, f64>, f64) -> (f64, f64, f64) = |p, x| p.d2(x);
const _: for<'a, 'b> fn(&'a Probe<'b, f64>) -> u32 = |p| p.calls();

/// One fixture row: id, family, params, a, b, root, halfwidth.
struct Row {
    id: String,
    family: String,
    params: Vec<f64>,
    a: f64,
    b: f64,
    root: f64,
    halfwidth: f64,
}

fn rows() -> Vec<Row> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../tests/fixtures/problems.tsv"
    );
    let text = std::fs::read_to_string(path).unwrap_or_default();
    let num = |s: &str| s.parse::<f64>().unwrap_or(f64::NAN);
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("id\t"))
        .map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            assert_eq!(f.len(), 11, "bad row {line:?}");
            let [id, family, params, a, b, _, root, _, _, _, halfwidth] =
                <[&str; 11]>::try_from(f).unwrap_or_default();
            Row {
                id: id.to_string(),
                family: family.to_string(),
                params: if params == "-" {
                    Vec::new()
                } else {
                    params.split(',').map(num).collect()
                },
                a: num(a),
                b: num(b),
                root: num(root),
                halfwidth: num(halfwidth),
            }
        })
        .collect()
}

/// -1, 0 or 1; `None` for NaN.
fn sign(v: f64) -> Option<i32> {
    if v > 0.0 {
        Some(1)
    } else if v < 0.0 {
        Some(-1)
    } else if v == 0.0 {
        Some(0)
    } else {
        None
    }
}

fn pairs() -> Vec<(Problem, Row)> {
    let problems = common::catalog();
    let rows = rows();
    assert_eq!(problems.len(), rows.len());
    assert!(rows.len() > 200);
    problems.into_iter().zip(rows).collect()
}

#[test]
fn catalog_names_ids_and_params_match_the_fixture() {
    for (p, r) in pairs() {
        assert_eq!(p.id, r.id);
        assert_eq!(p.family.name(), r.family, "{}", p.id);
        let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
        assert_eq!(bits(&p.params), bits(&r.params), "{}", p.id);
        assert_eq!(
            (p.a.to_bits(), p.b.to_bits()),
            (r.a.to_bits(), r.b.to_bits())
        );
    }
}

#[test]
fn catalog_ends_have_strict_opposite_signs() {
    for (p, _) in pairs() {
        let (fa, fb) = (sign(p.f(p.a)), sign(p.f(p.b)));
        assert!(fa.is_some() && fb.is_some(), "{}: NaN at an end", p.id);
        assert_eq!(fa.zip(fb).map(|(x, y)| x * y), Some(-1), "{}", p.id);
    }
}

#[test]
fn catalog_sign_change_is_within_the_halfwidth_of_the_oracle_root() {
    for (p, r) in pairs() {
        // A correct sign change of the float function lies within `halfwidth` of the root
        // (fixture header); the slack covers the rounding of the root to f64.
        let s = 4.0 * f64::EPSILON * r.root.abs() + f64::MIN_POSITIVE;
        let lo = (r.root - r.halfwidth - s).max(p.a);
        let hi = (r.root + r.halfwidth + s).min(p.b);
        let (sl, sh) = (sign(p.f(lo)), sign(p.f(hi)));
        assert!(sl.is_some() && sh.is_some(), "{}: NaN near the root", p.id);
        assert!(
            sl.zip(sh).is_some_and(|(x, y)| x * y <= 0),
            "{}: no sign change in [{lo}, {hi}]",
            p.id
        );
    }
}

#[test]
fn fun7_flat_zone_ends_with_the_sign_of_the_formula_branch() {
    let rows = all_of("fun7");
    assert_ne!(rows, Vec::<Problem>::new());
    for p in rows {
        // Inside the flat zone the value is +0.0; the formula branch x * exp(-1/x^2) gives a
        // zero with the sign of x once exp underflows, so the zone ends show the bound.
        for x in [-1e-4, 1e-4, 0.0, 3.8e-4] {
            assert_eq!(p.f(x).to_bits(), 0.0_f64.to_bits(), "fun7 at {x}");
        }
        let edge = p.f(-3.8e-4);
        assert!(
            edge == 0.0 && edge.is_sign_negative(),
            "fun7 at -3.8e-4: {edge}"
        );
        assert!(p.f(-0.5) < 0.0 && p.f(0.5) > 0.0);
    }
}

fn all_of(family: &str) -> Vec<Problem> {
    common::catalog()
        .into_iter()
        .filter(|p| p.family.name() == family)
        .collect()
}

#[test]
fn fun2_to_fun4_rise_through_the_root_with_their_published_growth() {
    // 1 - 1/x^2 rises on x > 0, and (x - 3)^3 and 6 (x - 2)^5 rise everywhere.
    for name in ["fun2", "fun3", "fun4"] {
        let rows = all_of(name);
        assert_ne!(rows, Vec::<Problem>::new(), "{name}");
        for p in rows {
            assert!(p.f(p.a) < 0.0 && p.f(p.b) > 0.0, "{}: ends", p.id);
            assert!(p.f(4.0) < p.f(5.0), "{}: rises between 4 and 5", p.id);
        }
    }
    // A cube: doubling the distance from the root at 3 multiplies the value by 8 exactly.
    for p in all_of("fun3") {
        assert_eq!(p.f(5.0).to_bits(), (8.0 * p.f(4.0)).to_bits());
        assert_eq!(p.f(1.0).to_bits(), (8.0 * p.f(2.0)).to_bits());
    }
}

#[cfg(feature = "catalog")]
#[test]
fn exported_catalog_callback_matches_the_catalog() {
    use core::ffi::c_void;
    for (i, (p, _)) in pairs().into_iter().enumerate() {
        let mut index = u32::try_from(i).unwrap_or(u32::MAX);
        let ctx = (&raw mut index).cast::<c_void>();
        for x in [p.a, p.b, f64::midpoint(p.a, p.b)] {
            // SAFETY: ctx points to a live, aligned u32 index for the call.
            let got = unsafe { ricemath_roots_capi::catalog::rm_roots_catalog_f(x, ctx) };
            assert_eq!(got.to_bits(), p.f(x).to_bits(), "{} at {x}", p.id);
        }
    }
}
