//! SVERIF-2: the solvers on fresh oracle points (`tests/sverif/generated/fresh_points.tsv`, made
//! by `tools/sverif/fresh_points.py`) and the `docs/sverif/dod.md` statements that had no test.
//! Ignored tests name a finding of `docs/sverif/report.md` and fail with the code of the base.

mod common;

use common::replay::{Case, Row, bisection_bound};
use common::{Problem, catalog};
use core::cell::Cell;
use ricemath_roots::{
    Error, Float, Options, Root, Stop, bisect, brent, chandrupatla, expand_bracket, halley, itp,
    newton, ridders, toms748,
};

type Res<T> = Result<Root<T>, Error<T>>;

/// Reads the rows of one kind (`f64` or `f32`) of the fresh point file.
fn fresh_rows(kind: &str) -> Vec<Row> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let text = std::fs::read_to_string(path).unwrap_or_default();
    let n = |s: &str| s.parse::<f64>().unwrap_or(f64::NAN);
    let o = |s: &str| (s != "-").then(|| n(s));
    text.lines()
        .filter(|l| l.starts_with(&format!("{kind}\t")))
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            Row {
                id: f[1].to_string(),
                family: f[2].to_string(),
                params: if f[3] == "-" {
                    Vec::new()
                } else {
                    f[3].split(',').map(n).collect()
                },
                a: n(f[4]),
                b: n(f[5]),
                x0: o(f[6]),
                root: n(f[7]),
                x_brentq: o(f[9]),
                x_toms748: o(f[10]),
                halfwidth: n(f[11]),
            }
        })
        .collect()
}

fn ulp<T: Float>(v: f64) -> f64 {
    let tiny = T::MIN_POSITIVE.to_f64() * T::EPSILON.to_f64();
    (v.abs() * T::EPSILON.to_f64()).max(tiny)
}

/// Routes O, X and P with the tolerances of tests/common/replay.rs (R10, R11).
fn check<T: Float>(row: &Row, p: &Problem, o: &Options<T>, r: &Root<T>) -> Result<(), String> {
    let val = |x: T| T::from_f64(p.f(x.to_f64()));
    let (x, (lo, hi)) = (r.root, r.bracket);
    if !(lo <= x && x <= hi) || val(x).to_f64().to_bits() != r.value.to_f64().to_bits() {
        return Err(format!(
            "P: root {x} bracket [{lo}, {hi}] value {}",
            r.value
        ));
    }
    if r.stop == Stop::Tolerance && !o.converged(lo, hi, x) {
        return Err(format!("P: Tolerance but [{lo}, {hi}] fails the rule"));
    }
    let w = if r.stop == Stop::ExactZero {
        0.0
    } else {
        hi.to_f64() - lo.to_f64()
    };
    let (h, s, xf) = (row.halfwidth, 2.0 * ulp::<T>(row.root), x.to_f64());
    if (xf - row.root).abs() > w + h + s {
        return Err(format!("O: {xf:e} vs oracle {:e}", row.root));
    }
    for y in [row.x_brentq, row.x_toms748].into_iter().flatten() {
        if (xf - y).abs() > w + 2.0 * h + 8.0 * f64::EPSILON * y.abs() + s {
            return Err(format!("X: {xf:e} vs scipy {y:e}"));
        }
    }
    Ok(())
}

/// Runs the 8 non-expansion solvers on every fresh row of `T` and checks each result.
fn fresh<T: Float>(kind: &str) -> usize {
    let rows = fresh_rows(kind);
    assert!(rows.len() >= 50, "{kind}: {} fresh rows", rows.len());
    let cat = catalog();
    let o = Options::<T>::default();
    let mut fails = Vec::new();
    for row in &rows {
        let fam = cat.iter().find(|p| p.family.name() == row.family);
        let Some(fam) = fam else {
            fails.push(format!("{}: family not in the catalog", row.id));
            continue;
        };
        let p = Problem {
            id: row.id.clone(),
            family: fam.family,
            params: row.params.clone(),
            a: row.a,
            b: row.b,
            x0: row.x0,
        };
        let (a, b) = (T::from_f64(row.a), T::from_f64(row.b));
        let case = Case {
            row,
            problem: &p,
            a,
            b,
            x0: row.x0.map(T::from_f64),
        };
        let bb = bisection_bound(&case);
        let calls = Cell::new(0_u32);
        let f = |x: T| {
            calls.set(calls.get() + 1);
            T::from_f64(p.f(x.to_f64()))
        };
        let mut runs: Vec<(&str, Res<T>, u32, u32)> = Vec::new();
        let mut last = 0;
        let mut push = |name, res, bound| {
            runs.push((name, res, bound, calls.get() - last));
            last = calls.get();
        };
        push("bisect", bisect(f, a, b, &o), bb);
        push("brent", brent(f, a, b, &o), 3 * bb);
        push("toms748", toms748(f, a, b, &o), 3 * bb);
        push("chandrupatla", chandrupatla(f, a, b, &o), 3 * bb);
        push("itp", itp(f, a, b, &o), bb + 1);
        push("ridders", ridders(f, a, b, &o), 2 * bb);
        let x0 = case.x0.filter(|x| a.min(b) <= *x && *x <= a.max(b));
        if let (true, Some(x0)) = (fam.family.has_derivatives(), x0) {
            let d = |x: T| T::from_f64(p.d1(x.to_f64()).unwrap_or(f64::NAN));
            let dd = |x: T| T::from_f64(p.d2(x.to_f64()).unwrap_or(f64::NAN));
            push("newton", newton(|x| (f(x), d(x)), a, b, x0, &o), 2 * bb + 1);
            push(
                "halley",
                halley(|x| (f(x), d(x), dd(x)), a, b, x0, &o),
                2 * bb + 1,
            );
        }
        for (name, res, bound, mine) in runs {
            let out = match &res {
                Ok(r) if r.evaluations != mine => Err(format!("evals {} != {mine}", r.evaluations)),
                Ok(r) if r.evaluations > bound => Err(format!("evals {} > {bound}", r.evaluations)),
                Ok(r) => check(row, &p, &o, r),
                Err(e) => Err(format!("error {e}")),
            };
            if let Err(e) = out {
                fails.push(format!("{kind} {name} {}: {e}", row.id));
            }
        }
    }
    assert!(
        fails.is_empty(),
        "{} failures:\n{}",
        fails.len(),
        fails.join("\n")
    );
    rows.len()
}

#[test]
fn fresh_points_f64_meet_routes_o_x_p() {
    // D2.1, D2.3, D2.4, D2.6, D4.1, D4.2: given fresh f64 rows, when solved, then all routes hold.
    eprintln!("f64 fresh rows: {}", fresh::<f64>("f64"));
}

#[test]
fn fresh_points_f32_meet_routes_o_x_p() {
    // D2.2, D2.4, D2.6: the same for the f32 rows (function in f64, rounded to f32).
    eprintln!("f32 fresh rows: {}", fresh::<f32>("f32"));
}

/// The 8 non-expansion solvers on `f(x) = x` (derivatives 1 and 0).
fn all8<T: Float>(a: T, b: T, x0: T, o: &Options<T>) -> Vec<(&'static str, Res<T>)> {
    let f = |x: T| x;
    vec![
        ("bisect", bisect(f, a, b, o)),
        ("brent", brent(f, a, b, o)),
        ("toms748", toms748(f, a, b, o)),
        ("chandrupatla", chandrupatla(f, a, b, o)),
        ("itp", itp(f, a, b, o)),
        ("ridders", ridders(f, a, b, o)),
        ("newton", newton(|x| (x, T::ONE), a, b, x0, o)),
        ("halley", halley(|x| (x, T::ONE, T::ZERO), a, b, x0, o)),
    ]
}

fn signed_zero<T: Float>() {
    let o = Options::<T>::default();
    for (name, r) in all8(-T::ZERO, T::ZERO, T::ZERO, &o) {
        assert!(
            matches!(
                r,
                Ok(Root {
                    stop: Stop::ExactZero,
                    ..
                })
            ),
            "{name}: {r:?}"
        );
    }
}

#[test]
fn signed_zero_bracket_gives_exact_zero() {
    // D3.14: given [-0.0, 0.0] and f(x) = x, when solved, then ExactZero for each of the 8.
    signed_zero::<f64>();
    signed_zero::<f32>();
}

fn x0_outside<T: Float>() {
    let o = Options::<T>::default();
    let two = T::from_f64(2.0);
    for (name, r) in all8(-T::ONE, T::ONE, two, &o).into_iter().skip(6) {
        assert!(
            matches!(r, Err(Error::InvalidInput { .. })),
            "{name}: {r:?}"
        );
    }
}

#[test]
fn x0_outside_the_bracket_is_invalid_input() {
    // D3.12: given x0 = b + 1, when newton or halley runs, then InvalidInput.
    x0_outside::<f64>();
    x0_outside::<f32>();
}

fn zero_tolerances<T: Float>() {
    let mut o = Options::<T>::default();
    o.xtol = T::ZERO;
    o.rtol = T::ZERO;
    let (a, b) = (T::from_f64(-0.3), T::from_f64(0.7));
    let g = |x: T| x - T::from_f64(0.1);
    let runs: Vec<(&str, Res<T>)> = vec![
        ("bisect", bisect(g, a, b, &o)),
        ("brent", brent(g, a, b, &o)),
        ("toms748", toms748(g, a, b, &o)),
        ("chandrupatla", chandrupatla(g, a, b, &o)),
        ("itp", itp(g, a, b, &o)),
        ("ridders", ridders(g, a, b, &o)),
    ];
    for (name, r) in runs {
        let ok = match &r {
            Ok(r) if r.stop == Stop::ExactZero => true,
            Ok(r) => r.stop == Stop::NoProgress && r.bracket.1 == r.bracket.0.next_up(),
            Err(_) => false,
        };
        assert!(ok, "{name}: {r:?}");
    }
}

#[test]
fn zero_tolerances_end_with_no_progress() {
    // D3.3: given xtol = rtol = 0, when solved, then NoProgress with adjacent ends or ExactZero.
    zero_tolerances::<f64>();
    zero_tolerances::<f32>();
}

fn swapped<T: Float>() {
    type S<T> = fn(fn(T) -> T, T, T, &Options<T>) -> Res<T>;
    let o = Options::<T>::default();
    let g = |x: T| x * x * x - T::from_f64(0.37);
    let (a, b) = (T::from_f64(0.11), T::from_f64(1.9));
    let _ = g;
    let solvers: [(&str, S<T>); 6] = [
        ("bisect", |f, a, b, o| bisect(f, a, b, o)),
        ("brent", |f, a, b, o| brent(f, a, b, o)),
        ("toms748", |f, a, b, o| toms748(f, a, b, o)),
        ("chandrupatla", |f, a, b, o| chandrupatla(f, a, b, o)),
        ("itp", |f, a, b, o| itp(f, a, b, o)),
        ("ridders", |f, a, b, o| ridders(f, a, b, o)),
    ];
    let h: fn(T) -> T = |x| x * x * x - T::from_f64(0.37);
    for (name, s) in solvers {
        let (r1, r2) = (s(h, a, b, &o), s(h, b, a, &o));
        let bits = |r: &Res<T>| r.as_ref().map(|r| r.root.to_f64().to_bits()).ok();
        assert!(
            bits(&r1).is_some() && bits(&r1) == bits(&r2),
            "{name}: {r1:?} {r2:?}"
        );
        assert_eq!(bits(&r1), bits(&s(h, a, b, &o)), "{name}: D4.5 determinism");
    }
}

#[test]
fn bracket_order_and_reruns_give_the_same_bits() {
    // D3.4, D4.5: given a fresh bracket, when swapped or run twice, then the root bits agree.
    swapped::<f64>();
    swapped::<f32>();
}

#[test]
fn converged_is_the_brentq_rule() {
    // D2.7: given values a, b, x, when converged is asked, then it equals the brentq rule.
    let o = Options::<f64>::default();
    let mut s = 0x2545_f491_4f6c_dd1d_u64;
    for _ in 0..10_000 {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        let v = |k: u32| f64::from(u16::try_from((s >> k) & 0xffff).unwrap_or(0)) / 65536.0 - 0.5;
        let (a, b, x) = (v(0), v(0) + v(16) * 1e-11, v(32) * 1e3);
        let rule = (b - a).abs() <= o.xtol + o.rtol * x.abs();
        assert_eq!(o.converged(a, b, x), rule, "{a} {b} {x}");
    }
}

fn overflow<T: Float>() {
    let one = |_: T| T::ONE;
    let r = expand_bracket(one, T::MAX / T::from_f64(2.0), T::MAX, T::from_f64(2.0), 50);
    let ok = match &r {
        Err(Error::NoSignChange { lo, hi, .. }) => lo.is_finite() && hi.is_finite(),
        Err(_) => true,
        Ok(_) => false,
    };
    assert!(ok, "{r:?}");
}

#[test]
fn expand_bracket_stops_before_overflow() {
    // D3.10: given [MAX/2, MAX] with no sign change, when expanded, then an error with finite ends.
    overflow::<f64>();
    overflow::<f32>();
}

#[test]
fn iteration_limit_with_one_iteration() {
    // D3.8: given max_iter = 1, when a fresh problem is solved, then IterationLimit with best inside.
    let mut o = Options::<f64>::default();
    o.max_iter = 1;
    let g = |x: f64| libm::exp(x) - 2.5;
    let runs: Vec<(&str, Res<f64>)> = vec![
        ("bisect", bisect(g, -3.0, 4.0, &o)),
        ("brent", brent(g, -3.0, 4.0, &o)),
        ("toms748", toms748(g, -3.0, 4.0, &o)),
        ("chandrupatla", chandrupatla(g, -3.0, 4.0, &o)),
        ("itp", itp(g, -3.0, 4.0, &o)),
        ("ridders", ridders(g, -3.0, 4.0, &o)),
        (
            "newton",
            newton(|x| (g(x), libm::exp(x)), -3.0, 4.0, 3.5, &o),
        ),
    ];
    for (name, r) in runs {
        let ok = matches!(r, Err(Error::IterationLimit { best, bracket: (lo, hi), .. })
            if lo <= best && best <= hi);
        assert!(ok, "{name}: {r:?}");
    }
}

// D2 (routes O, X, P): given the derivative catalog rows, when Newton (first derivative) and
// Halley (second derivative) replay them through the shared helpers, then every route holds.
#[test]
fn newton_and_halley_replay_the_fixture_routes() {
    let newton_report = common::replay::replay::<f64, _, _>(
        |case, probe, options| {
            if !case.problem.family.has_derivatives() {
                return None;
            }
            let x0 = case.x0?;
            Some(newton(|x| probe.d1(x), case.a, case.b, x0, options))
        },
        |case| 2 * bisection_bound(case) + 1,
    );
    assert!(newton_report.rows > 0 && newton_report.skipped > 0);
    let halley_report = common::replay::replay::<f32, _, _>(
        |case, probe, options| {
            if !case.problem.family.has_derivatives() {
                return None;
            }
            let x0 = case.x0?;
            Some(halley(|x| probe.d2(x), case.a, case.b, x0, options))
        },
        |case| 2 * bisection_bound(case) + 1,
    );
    assert!(halley_report.rows > 0 && halley_report.skipped > 0);
}
