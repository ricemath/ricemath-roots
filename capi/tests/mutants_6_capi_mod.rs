//! Checks of the boundary branches of the shared test catalog (`tests/common/mod.rs`):
//! the `aps15` cut in `Problem::f`, the `aps15` second derivative and the `aps13` overflow
//! bound. The problems come from the catalog itself; no catalog value is typed here.
#[path = "../../tests/common/mod.rs"]
mod common;

use common::replay::{Case, Probe, Report, bisection_bound, replay};
use common::{Family, Problem};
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
const _: for<'a, 'b> fn(&'a Case<'b, f64>) -> Option<f64> = |c| c.x0;
const _: for<'a, 'b> fn(&'a Probe<'b, f64>, f64) -> f64 = |p, x| p.f(x);
const _: for<'a, 'b> fn(&'a Probe<'b, f64>, f64) -> (f64, f64) = |p, x| p.d1(x);
const _: for<'a, 'b> fn(&'a Probe<'b, f64>, f64) -> (f64, f64, f64) = |p, x| p.d2(x);
const _: for<'a, 'b> fn(&'a Probe<'b, f64>) -> u32 = |p| p.calls();

/// The first catalog problem of a family.
fn first_of(family: Family) -> Option<Problem> {
    common::catalog().into_iter().find(|p| p.family == family)
}

/// The point where `aps15` leaves its exponential branch (`aps15_cut` is private there).
fn aps15_cut(p0: f64) -> f64 {
    2.0 * 1e-3 / (1.0 + p0)
}

/// Kills `x > aps15_cut(p0)` to `>=` in `Problem::f`: at the cut the value comes from the
/// exponential, which for some parameters is not bit-equal to the constant `e - 1.859`.
#[test]
fn aps15_value_at_the_cut_is_from_the_exponential_branch() {
    let constant = core::f64::consts::E - 1.859;
    let mut problem = first_of(Family::Aps15).expect("aps15 is in the catalog");
    let mut differs = 0;
    for n in 1..=2000_u32 {
        let p0 = f64::from(n);
        problem.params = vec![p0];
        let cut = aps15_cut(p0);
        let at_cut = problem.f(cut);
        assert!((at_cut - constant).abs() < 1e-12, "p0 {p0}: {at_cut}");
        assert_eq!(
            problem.f(cut.next_up()).to_bits(),
            constant.to_bits(),
            "p0 {p0}"
        );
        if at_cut.to_bits() != constant.to_bits() {
            differs += 1;
        }
    }
    assert!(
        differs > 0,
        "no parameter shows the exponential branch at the cut"
    );
}

/// Kills `k * x` to `k + x` and `k / x` in `Problem::d2` for `aps15`: inside the bracket the
/// second derivative is finite and is the slope of the first derivative.
#[test]
fn aps15_second_derivative_is_the_slope_of_the_first() {
    for problem in common::catalog()
        .into_iter()
        .filter(|p| p.family == Family::Aps15)
    {
        let x = aps15_cut(problem.params[0]) / 2.0;
        let h = x * 1e-4;
        let d2 = problem.d2(x).expect("aps15 has a second derivative");
        let up = problem.d1(x + h).expect("aps15 has a first derivative");
        let down = problem.d1(x - h).expect("aps15 has a first derivative");
        let slope = (up - down) / (2.0 * h);
        assert!(d2.is_finite() && d2 > 0.0, "{}: d2 {d2}", problem.id);
        assert!(
            ((d2 - slope) / d2).abs() < 1e-6,
            "{}: d2 {d2}, slope {slope}",
            problem.id
        );
    }
}

/// Kills `y > log(f64::MAX)` to `>=` in `aps13_y`: at a point where `1 / x^2` equals the
/// bound exactly, the value is the tiny, non-zero quotient, not the overflow value 0.
#[test]
fn aps13_value_at_the_overflow_bound_is_not_zero() {
    let bound = libm::log(f64::MAX);
    let mut x = 1.0 / bound.sqrt();
    for _ in 0..100_000 {
        if 1.0 / (x * x) <= bound {
            break;
        }
        x = x.next_up();
    }
    while 1.0 / (x * x) < bound {
        x = x.next_down();
    }
    assert_eq!(
        (1.0 / (x * x)).to_bits(),
        bound.to_bits(),
        "no point at the bound near {x}"
    );
    let problem = first_of(Family::Aps13).expect("aps13 is in the catalog");
    for point in [x, -x] {
        let got = problem.f(point);
        assert!(got != 0.0 && got.is_finite(), "aps13 at {point}: {got}");
        let d1 = problem.d1(point).expect("aps13 has a first derivative");
        assert!(d1 != 0.0 && d1.is_finite(), "aps13 d1 at {point}: {d1}");
    }
    // Past the bound the value is the overflow value 0.
    assert_eq!(problem.f(x * 0.5).to_bits(), 0.0_f64.to_bits());
}

// Without the feature `catalog` the library does not compile `capi/src/catalog.rs`, so a
// default-feature mutation run cannot reach it. This test crate then compiles that file
// itself. With the feature on, the library exports the same symbols, so the file is not
// compiled here and `capi/tests/mutants_2_catalog.rs` checks the library copy.
#[cfg(not(feature = "catalog"))]
#[path = "../src/catalog.rs"]
pub mod catalog_source;

/// Kills the `catalog` body (`Vec::leak(Vec::new())`) and the constant returns 0 and 1 of
/// `rm_roots_catalog_len`: the length is the length of the shared catalog, which has more
/// than one problem.
#[cfg(not(feature = "catalog"))]
#[test]
fn catalog_len_is_the_length_of_the_shared_catalog() {
    let expected = u32::try_from(common::catalog().len()).expect("catalog length fits u32");
    assert!(expected > 1, "the shared catalog has {expected} problems");
    assert_eq!(catalog_source::rm_roots_catalog_len(), expected);
    // A second call reads the cached catalog and gives the same length.
    assert_eq!(catalog_source::rm_roots_catalog_len(), expected);
}
