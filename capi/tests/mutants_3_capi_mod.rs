//! Checks of the shared test catalog (`tests/common/mod.rs`): derivatives, start points and
//! the branch ends of the piecewise families.
//!
//! The derivative checks compare `d1` with a central difference of `f`, and `d2` with a
//! central difference of `d1`, so each of the three functions is checked by another one.
//! The start points are compared with the oracle fixture (route O, made by `tools/oracle`).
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

/// The fixture columns `id`, `x0` and `root` of each row, in file order.
fn fixture() -> Vec<(String, Option<f64>, f64)> {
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
            let [id, _, _, _, _, x0, root, _, _, _, _] =
                <[&str; 11]>::try_from(f).unwrap_or_default();
            (id.to_string(), (x0 != "-").then(|| num(x0)), num(root))
        })
        .collect()
}

/// Catalog rows with their fixture root.
fn pairs() -> Vec<(Problem, f64)> {
    let problems = common::catalog();
    let rows = fixture();
    assert_eq!(problems.len(), rows.len());
    assert!(rows.len() > 200);
    problems
        .into_iter()
        .zip(rows)
        .map(|(p, (id, _, root))| {
            assert_eq!(p.id, id);
            (p, root)
        })
        .collect()
}

/// True when `d` agrees with a central difference of `g` at `x` for some step.
fn agrees(g: &dyn Fn(f64) -> f64, x: f64, d: f64) -> bool {
    let s = x.abs().max(1e-300);
    let gx = g(x).abs();
    (1..=12).any(|k| {
        let h = s * 10f64.powi(-k);
        let fd = (g(x + h) - g(x - h)) / ((x + h) - (x - h));
        let tol = 1e-5 * d.abs().max(fd.abs()) + 1e-9 * (1.0 + gx);
        fd.is_finite() && (fd - d).abs() <= tol
    })
}

/// Sample points of a row: points of the bracket, the start point and points at the root.
fn points(p: &Problem, root: f64) -> Vec<f64> {
    let mut v: Vec<f64> = [0.13, 0.31, 0.5, 0.77, 0.91]
        .iter()
        .map(|t| p.a + (p.b - p.a) * t)
        .collect();
    v.extend(p.x0);
    v.extend([root, root * 0.7, root * 1.3, root * 0.999_9]);
    v.retain(|x| *x > p.a && *x < p.b && *x != 0.0);
    v
}

#[test]
fn first_derivative_is_the_slope_of_the_function() {
    let mut checked = 0;
    for (p, root) in pairs() {
        for x in points(&p, root) {
            let Some(d) = p.d1(x) else { continue };
            assert!(agrees(&|t| p.f(t), x, d), "{}: d1({x}) = {d}", p.id);
            checked += 1;
        }
    }
    assert!(checked > 500, "{checked}");
}

#[test]
fn second_derivative_is_the_slope_of_the_first() {
    let mut checked = 0;
    for (p, root) in pairs() {
        for x in points(&p, root) {
            let Some(d) = p.d2(x) else { continue };
            let d1 = |t: f64| p.d1(t).unwrap_or(f64::NAN);
            assert!(agrees(&d1, x, d), "{}: d2({x}) = {d}", p.id);
            checked += 1;
        }
    }
    assert!(checked > 500, "{checked}");
}

#[test]
fn derivatives_exist_for_the_families_that_have_them() {
    for (p, root) in pairs() {
        let has = p.family.has_derivatives();
        assert_eq!(p.d1(root).is_some(), has, "{}", p.id);
        assert_eq!(p.d2(root).is_some(), has, "{}", p.id);
    }
}

#[test]
fn start_points_match_the_fixture() {
    let rows = fixture();
    let problems = common::catalog();
    assert_eq!(problems.len(), rows.len());
    for (p, (id, x0, _)) in problems.iter().zip(rows) {
        assert_eq!(p.id, id);
        assert_eq!(p.x0.map(f64::to_bits), x0.map(f64::to_bits), "{id}");
    }
}

fn all_of(family: &str) -> Vec<Problem> {
    common::catalog()
        .into_iter()
        .filter(|p| p.family.name() == family)
        .collect()
}

#[test]
fn f4_steps_at_one_with_slope_one_tenth() {
    let rows = all_of("f4");
    assert_ne!(rows, Vec::<Problem>::new());
    for p in rows {
        assert_eq!(p.f(1.0).to_bits(), 0.0_f64.to_bits());
        let (lo, hi) = (1.0 - f64::EPSILON / 2.0, 1.0 + f64::EPSILON);
        assert!(p.f(lo) < -0.8 && p.f(hi) > 1.0, "{}: step at 1", p.id);
        // Slope 0.1 on each side, and a jump of 2 across 1.
        for (x, y) in [(2.0, 3.0), (-1.0, 0.5), (1.25, 1.5)] {
            let slope = (p.f(y) - p.f(x)) / (y - x);
            assert!((slope - 0.1).abs() < 1e-12, "{}: slope {slope}", p.id);
        }
        let jump = p.f(1.5) - p.f(0.5);
        assert!((jump - 2.1).abs() < 1e-12, "{}: jump {jump}", p.id);
    }
}

#[test]
fn f5_is_the_reciprocal_of_one_minus_x_except_at_one() {
    let rows = all_of("f5");
    assert_ne!(rows, Vec::<Problem>::new());
    for p in rows {
        assert_eq!(p.f(1.0).to_bits(), 0.0_f64.to_bits());
        for x in [-3.0, 0.0, 0.5, 1.5, 2.0, 7.0] {
            let back = p.f(x) * (1.0 - x);
            assert!((back - 1.0).abs() < 1e-14, "{}: at {x}: {back}", p.id);
        }
    }
}

#[test]
fn f1_to_f3_are_zero_at_their_integer_roots() {
    for (name, roots) in [("f1", 0..2), ("f2", 1..2), ("f3", 0..4)] {
        let rows = all_of(name);
        assert_ne!(rows, Vec::<Problem>::new());
        for p in rows {
            for r in roots.clone() {
                assert_eq!(p.f(f64::from(r)), 0.0, "{} at {r}", p.id);
            }
            assert_eq!(p.f(-1.0), p.f(-1.0).abs(), "{}: sign left of roots", p.id);
            assert!(p.f(-1.0) > 0.0 || name == "f2", "{}", p.id);
        }
    }
}

#[test]
fn aps02_falls_from_each_pole_and_rises_to_the_next() {
    let rows = all_of("aps02");
    assert_eq!(rows.len(), 10);
    for p in rows {
        // The term with the pole at the left end dominates: f -> -inf on the right of it.
        assert!(p.f(p.a) < -1e6 && p.f(p.b) > 1e6, "{}", p.id);
        assert!(p.d1(p.a).unwrap_or(0.0) > 1e6, "{}", p.id);
    }
}

#[test]
fn aps13_is_flat_zero_where_exp_overflows() {
    let rows = all_of("aps13");
    assert_eq!(rows.len(), 1);
    for p in rows {
        for x in [0.0, 1e-300, -1e-200, 1e-20, 1e-3, 1e-2] {
            assert_eq!(p.f(x), 0.0, "f at {x}");
            assert_eq!(p.d1(x), Some(0.0), "d1 at {x}");
            assert_eq!(p.d2(x), Some(0.0), "d2 at {x}");
        }
        // Next to the overflow bound the value is tiny but not NaN.
        let bound = libm::sqrt(1.0 / libm::log(f64::MAX));
        for x in [bound * 0.999, bound * 1.001] {
            assert!(p.f(x).is_finite() && p.f(x) >= 0.0, "f at {x}");
            assert!(p.d1(x).is_some_and(f64::is_finite), "d1 at {x}");
        }
        assert!(p.f(-1.0) < 0.0 && p.f(1.0) > 0.0);
    }
}

#[test]
fn aps14_is_flat_left_of_zero() {
    let rows = all_of("aps14");
    assert_eq!(rows.len(), 40);
    for p in rows {
        let left = p.f(-1.0);
        assert!(left < 0.0, "{}", p.id);
        // f is continuous at 0 and flat on the left, so the left slopes are 0.
        assert_eq!(p.f(0.0).to_bits(), left.to_bits(), "{}", p.id);
        assert_eq!(p.f(-500.0).to_bits(), left.to_bits(), "{}", p.id);
        assert_eq!(p.d1(0.0), Some(0.0), "{}", p.id);
        assert_eq!(p.d2(0.0), Some(0.0), "{}", p.id);
        assert!(p.d1(1e-9).unwrap_or(0.0) > 0.0, "{}", p.id);
    }
}

#[test]
fn aps15_rises_through_the_root_and_is_flat_at_the_right_end() {
    let mut rows = 0;
    for (p, root) in pairs() {
        if p.family.name() != "aps15" {
            continue;
        }
        rows += 1;
        assert!(root > 0.0 && root < p.b, "{}", p.id);
        // Strictly rising at the root, flat at the right end with the value e - 1.859.
        assert!(p.d1(root).unwrap_or(0.0) > 0.0, "{}", p.id);
        assert!(p.d2(root).unwrap_or(0.0) > 0.0, "{}", p.id);
        assert_eq!(p.d1(p.b), Some(0.0), "{}", p.id);
        assert_eq!(p.d2(p.b), Some(0.0), "{}", p.id);
        let top = p.f(p.b);
        assert!(
            (top - (core::f64::consts::E - 1.859)).abs() < 1e-15,
            "{}",
            p.id
        );
        // The function never goes above its flat right part, and is flat on the left.
        let n = 4000;
        for i in 0..=n {
            let x = p.b * f64::from(i) / f64::from(n);
            assert!(p.f(x) <= top + 1e-12, "{} at {x}: {}", p.id, p.f(x));
        }
        assert_eq!(p.f(-1.0).to_bits(), p.f(p.a).to_bits(), "{}", p.id);
        assert!((p.f(0.0) - p.f(-1.0)).abs() < 1e-15, "{}", p.id);
    }
    assert_eq!(rows, 31);
}
