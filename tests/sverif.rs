//! SVERIF-2: the solvers on fresh oracle points (`tests/sverif/generated/fresh_points.tsv`, made
//! by `tools/sverif/fresh_points.py`) and the `docs/sverif/dod.md` statements that had no test.
//! Ignored tests name a finding of `docs/sverif/report.md` and fail with the code of the base.

mod common;

use common::replay::{Case, Row, bisection_bound, read_fixture};
use common::{Problem, catalog};
use core::cell::Cell;
use ricemath_roots::{
    Error, Float, Options, Root, Stop, bisect, brent, chandrupatla, expand_bracket, halley, itp,
    newton, ridders, toms748,
};

type Res<T> = Result<Root<T>, Error<T>>;

/// Reads the rows of one kind (`f64` or `f32`) of the fresh point file.
const FRESH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/sverif/generated/fresh_points.tsv"
);

fn fresh_rows(kind: &str) -> Vec<Row> {
    let text = std::fs::read_to_string(FRESH).unwrap_or_default();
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

// ---- SVERIF fix 3: the statements that SVERIF-2 left SKIPPED ("not checked"). ----

/// Value, first and second derivative of a test function.
type F3<'a, T> = &'a dyn Fn(T) -> (T, T, T);
/// Solver name, result and the closure count of the run.
type Run<T> = (&'static str, Res<T>, u32);

/// Runs the 8 non-expansion solvers on `g` and counts the closure calls of each run.
fn eight<T: Float>(g: F3<'_, T>, a: T, b: T, x0: T, o: &Options<T>) -> Vec<Run<T>> {
    let n = Cell::new(0_u32);
    let f = |x: T| {
        n.set(n.get() + 1);
        g(x).0
    };
    let fd = |x: T| {
        n.set(n.get() + 1);
        let v = g(x);
        (v.0, v.1)
    };
    let fdd = |x: T| {
        n.set(n.get() + 1);
        g(x)
    };
    let mut out = Vec::new();
    let mut take = |name, r: Res<T>| out.push((name, r, n.replace(0)));
    take("bisect", bisect(f, a, b, o));
    take("brent", brent(f, a, b, o));
    take("toms748", toms748(f, a, b, o));
    take("chandrupatla", chandrupatla(f, a, b, o));
    take("itp", itp(f, a, b, o));
    take("ridders", ridders(f, a, b, o));
    take("newton", newton(fd, a, b, x0, o));
    take("halley", halley(fdd, a, b, x0, o));
    out
}

fn t<T: Float>(x: f64) -> T {
    T::from_f64(x)
}

/// `x^3 - c`, with its derivatives.
fn cubic<T: Float>(c: f64) -> impl Fn(T) -> (T, T, T) {
    move |x: T| (x * x * x - t(c), t::<T>(3.0) * x * x, t::<T>(6.0) * x)
}

/// R12 bound B = 2 + ceil(log2(|b - a| / xtol)).
fn bound_b(a: f64, b: f64, xtol: f64) -> u32 {
    let v = 2.0 + libm::ceil(libm::log2((b - a).abs() / xtol));
    format!("{v:.0}").parse().unwrap_or(u32::MAX)
}

fn defaults<T: Float>() {
    let o = Options::<T>::default();
    assert_eq!(o.xtol.to_f64(), t::<T>(2e-12).to_f64());
    assert_eq!(o.rtol.to_f64(), (t::<T>(4.0) * T::EPSILON).to_f64());
    assert_eq!(o.max_iter, 100);
}

#[test]
fn defaults_are_the_brentq_defaults() {
    // D2.8: given Options::default(), when read, then xtol 2e-12, rtol 4 eps, max_iter 100.
    defaults::<f64>();
    defaults::<f32>();
}

fn non_finite_ends<T: Float>() {
    let o = Options::<T>::default();
    let g = cubic::<T>(0.37);
    for bad in [T::NAN, T::INFINITY, T::NEG_INFINITY] {
        let cases = [
            (bad, T::ONE, T::ZERO),
            (-T::ONE, bad, T::ZERO),
            (-T::ONE, T::ONE, bad),
        ];
        for (k, (a, b, x0)) in cases.into_iter().enumerate() {
            let runs = eight(&g, a, b, x0, &o);
            let runs = if k == 2 { &runs[6..] } else { &runs[..] };
            for (name, r, calls) in runs {
                let ok = matches!(r, Err(Error::InvalidInput { .. })) && *calls == 0;
                assert!(ok, "{name} {a} {b} {x0}: {r:?}, {calls} calls");
            }
            if k < 2 {
                let n = Cell::new(0_u32);
                let r = expand_bracket(
                    |x| {
                        n.set(n.get() + 1);
                        x
                    },
                    a,
                    b,
                    t(2.0),
                    10,
                );
                assert!(
                    matches!(r, Err(Error::InvalidInput { .. })) && n.get() == 0,
                    "{r:?}"
                );
            }
        }
    }
}

#[test]
fn non_finite_ends_are_invalid_input_before_evaluation() {
    // D3.1: given a NaN or infinite end or x0, when solved, then InvalidInput and 0 evaluations.
    non_finite_ends::<f64>();
    non_finite_ends::<f32>();
}

fn bad_options<T: Float>() {
    let g = cubic::<T>(0.37);
    let mut list = Vec::new();
    for v in [t(-1.0), T::NAN, T::INFINITY] {
        let mut o = Options::<T>::default();
        o.xtol = v;
        list.push(o);
        let mut o = Options::<T>::default();
        o.rtol = v;
        list.push(o);
    }
    let mut o = Options::<T>::default();
    o.max_iter = 0;
    list.push(o);
    for o in &list {
        for (name, r, _) in eight(&g, T::ZERO, T::ONE, t(0.5), o) {
            assert!(
                matches!(r, Err(Error::InvalidInput { .. })),
                "{name} {o:?}: {r:?}"
            );
        }
    }
}

#[test]
fn bad_options_are_invalid_input() {
    // D3.2: given xtol or rtol negative, NaN or infinite, or max_iter 0, then InvalidInput.
    bad_options::<f64>();
    bad_options::<f32>();
}

fn no_sign_change<T: Float>() {
    let o = Options::<T>::default();
    let g = |x: T| (x * x + T::ONE, t::<T>(2.0) * x, t::<T>(2.0));
    for (name, r, _) in eight(&g, t(2.0), t(-1.0), t(0.5), &o) {
        let ok = matches!(r, Err(Error::NoSignChange { lo, hi, f_lo, f_hi })
            if lo == t(-1.0) && hi == t(2.0) && f_lo == t(2.0) && f_hi == t(5.0));
        assert!(ok, "{name}: {r:?}");
    }
}

#[test]
fn same_sign_ends_give_no_sign_change_with_ordered_ends() {
    // D3.5: given f = x*x + 1 on [2, -1], when solved, then NoSignChange { -1, 2, 2, 5 }.
    no_sign_change::<f64>();
    no_sign_change::<f32>();
}

fn zero_at_end<T: Float>() {
    let o = Options::<T>::default();
    let g = |x: T| (x, T::ONE, T::ZERO);
    for (a, b, x0) in [(T::ZERO, T::ONE, t(0.5)), (-T::ONE, T::ZERO, t(-0.5))] {
        for (name, r, _) in eight(&g, a, b, x0, &o) {
            let ok = matches!(&r, Ok(r) if r.stop == Stop::ExactZero && r.root == T::ZERO);
            assert!(ok, "{name} [{a}, {b}]: {r:?}");
        }
        let r = expand_bracket(|x| x, a, b, t(2.0), 10);
        let ok = matches!(&r, Ok(k) if k.lo == T::ZERO || k.hi == T::ZERO);
        assert!(ok, "expand_bracket [{a}, {b}]: {r:?}");
    }
}

#[test]
fn zero_at_an_end_gives_exact_zero() {
    // D3.6: given f = x on [0, 1] and [-1, 0], when solved, then ExactZero at the end.
    zero_at_end::<f64>();
    zero_at_end::<f32>();
}

fn non_finite_inside<T: Float>(bad: T) {
    let o = Options::<T>::default();
    let (a, b) = (t::<T>(-1.0), t::<T>(2.0));
    let last = Cell::new(T::ZERO);
    let g = |x: T| {
        last.set(x);
        let v = if x == a || x == b { x } else { bad };
        (v, T::ONE, T::ZERO)
    };
    for (name, r, _) in eight(&g, a, b, t(0.5), &o) {
        let ok = matches!(r, Err(Error::NonFiniteValue { x, value })
            if a < x && x < b && !g(x).0.is_finite() && !value.is_finite()
                && value.is_nan() == bad.is_nan());
        assert!(ok, "{name}: {r:?}");
    }
    let r = expand_bracket(
        |x: T| {
            last.set(x);
            if x == t(0.5) || x == T::ONE {
                T::ONE
            } else {
                bad
            }
        },
        t(0.5),
        T::ONE,
        t(2.0),
        10,
    );
    let ok = matches!(r, Err(Error::NonFiniteValue { x, .. })
        if x.to_bits_u64() == last.get().to_bits_u64());
    assert!(ok, "expand_bracket: {r:?}");
}

#[test]
fn non_finite_value_inside_names_its_x() {
    // D3.7: given a closure that gives NaN or inf inside, then NonFiniteValue with that x (9 solvers).
    for bad in [f64::NAN, f64::INFINITY] {
        non_finite_inside::<f64>(bad);
        non_finite_inside::<f32>(t(bad));
    }
}

fn expand_errors<T: Float>() {
    for factor in [T::ONE, t(0.5), T::NAN, T::INFINITY] {
        let r = expand_bracket(|x| x - t(100.0), T::ONE, t(2.0), factor, 10);
        assert!(
            matches!(r, Err(Error::InvalidInput { .. })),
            "{factor}: {r:?}"
        );
    }
    let r = expand_bracket(|_: T| T::ONE, T::ONE, t(2.0), t(2.0), 3);
    let ok = matches!(r, Err(Error::NoSignChange { lo, hi, f_lo, f_hi })
        if lo < T::ONE && hi > t(2.0) && lo.is_finite() && hi.is_finite()
            && f_lo == T::ONE && f_hi == T::ONE);
    assert!(ok, "{r:?}");
}

#[test]
fn expand_bracket_rejects_bad_factor_and_ends_with_no_sign_change() {
    // D3.9: given factor 1, 0.5, NaN or inf, then InvalidInput; given no sign change, NoSignChange.
    expand_errors::<f64>();
    expand_errors::<f32>();
}

fn expand_widths<T: Float>() {
    let seen = core::cell::RefCell::new(Vec::new());
    let (a, b) = (T::ONE, t::<T>(2.0));
    let r = expand_bracket(
        |x: T| {
            seen.borrow_mut().push(x.to_f64());
            x - t(100.0)
        },
        a,
        b,
        t(2.0),
        20,
    );
    let k = r.unwrap_or_else(|e| panic!("{e:?}"));
    let w = k.hi.to_f64() - k.lo.to_f64();
    let steps = libm::log2(w);
    let near = (steps - libm::round(steps)).abs() <= 4.0 * f64::EPSILON * steps.abs().max(1.0);
    assert!(near && w > 1.0, "width {w} is not 2^k");
    let steps = format!("{:.0}", libm::round(steps))
        .parse::<u32>()
        .unwrap_or(0);
    assert!(
        k.evaluations <= 2 + 2 * steps,
        "{} evals, {steps} steps",
        k.evaluations
    );
    assert_eq!(k.evaluations as usize, seen.borrow().len());
    assert!(k.lo.to_f64() <= 100.0 && 100.0 <= k.hi.to_f64(), "{k:?}");
}

#[test]
fn expand_bracket_grows_by_the_factor() {
    // D2.11, D4.1 (expand): given [1, 2] and factor 2, then the width is 2^k and evals <= 2 + 2k.
    expand_widths::<f64>();
    expand_widths::<f32>();
}

fn bisect_after_expand<T: Float>() {
    let o = Options::<T>::default();
    let f = |x: T| x.exp() - t(2.5);
    let k = expand_bracket(f, t(3.0), t(3.5), t(2.0), 30).unwrap_or_else(|e| panic!("{e:?}"));
    let r = bisect(f, k.lo, k.hi, &o).unwrap_or_else(|e| panic!("{e:?}"));
    let root = libm::log(2.5);
    let w = r.bracket.1.to_f64() - r.bracket.0.to_f64();
    let err = (r.root.to_f64() - root).abs();
    assert!(
        err <= w + 2.0 * ulp::<T>(root) + ulp::<T>(root),
        "{r:?} vs {root}"
    );
}

#[test]
fn bisect_on_the_expanded_bracket_finds_the_root() {
    // D2.5: given a start interval with no sign change, when expanded and bisected, then route O holds.
    bisect_after_expand::<f64>();
    bisect_after_expand::<f32>();
}

fn flat_start<T: Float>() {
    let o = Options::<T>::default();
    let g = |x: T| (x * x * x - x, t::<T>(3.0) * x * x - T::ONE, t::<T>(6.0) * x);
    let x0 = T::ONE / t::<T>(3.0).sqrt();
    let (a, b) = (t::<T>(0.5), t::<T>(2.0));
    let bb = bound_b(0.5, 2.0, o.xtol.to_f64());
    for x0 in [x0, t(0.6)] {
        for (name, r, calls) in eight(&g, a, b, x0, &o).into_iter().skip(6) {
            let ok = matches!(&r, Ok(r) if (r.root.to_f64() - 1.0).abs()
                <= r.bracket.1.to_f64() - r.bracket.0.to_f64() + ulp::<T>(1.0)
                && r.evaluations == calls && calls <= 2 * bb + 1);
            assert!(
                ok,
                "{name} x0 {x0}: {r:?}, {calls} calls, bound {}",
                2 * bb + 1
            );
        }
    }
}

#[test]
fn newton_and_halley_survive_a_flat_start() {
    // D3.11: given f = x^3 - x and f'(x0) = 0, when solved, then the root 1 within the bound.
    flat_start::<f64>();
    flat_start::<f32>();
}

fn extreme_brackets<T: Float>() {
    // [-MAX, MAX] needs about 2 + log2(2 MAX / xtol) > 100 halvings: raise max_iter.
    let mut o = Options::<T>::default();
    o.max_iter = 3000;
    let tiny = T::MIN_POSITIVE * T::EPSILON;
    let g = move |x: T| (x - tiny, T::ONE, T::ZERO);
    let h = |x: T| (x - T::ONE, T::ONE, T::ZERO);
    let cases: [(F3<'_, T>, T, T, T, f64); 2] = [
        (
            &g,
            T::ZERO,
            t::<T>(4.0) * tiny,
            t::<T>(2.0) * tiny,
            tiny.to_f64(),
        ),
        (&h, -T::MAX, T::MAX, T::ZERO, 1.0),
    ];
    for (f, a, b, x0, root) in cases {
        for (name, r, _) in eight(f, a, b, x0, &o) {
            let ok = matches!(&r, Ok(r) if r.bracket.0 <= r.root && r.root <= r.bracket.1
                && r.root.is_finite()
                && (r.root.to_f64() - root).abs()
                    <= r.bracket.1.to_f64() - r.bracket.0.to_f64() + 2.0 * ulp::<T>(root));
            assert!(ok, "{name} [{a}, {b}]: {r:?}");
        }
    }
}

#[test]
fn subnormal_and_full_range_brackets() {
    // D3.13: given [0, 4 tiny] and [-MAX, MAX], when solved, then a root in the bracket, no overflow.
    extreme_brackets::<f64>();
    extreme_brackets::<f32>();
}

#[test]
fn halley_reaches_the_iteration_limit() {
    // D3.8, D3.16: given max_iter = 1, when halley runs, then IterationLimit (the 8th solver).
    let mut o = Options::<f64>::default();
    o.max_iter = 1;
    let e = libm::exp;
    let r = halley(|x| (e(x) - 2.5, e(x), e(x)), -3.0, 4.0, 3.5, &o);
    let ok = matches!(r, Err(Error::IterationLimit { best, bracket: (lo, hi), .. })
        if lo <= best && best <= hi);
    assert!(ok, "{r:?}");
}

fn attach_none<T: Float>() {
    use num_core::Dual;
    let res = Dual::<T, 1>::new(T::ZERO, [T::ONE]);
    for slope in [T::ZERO, -T::ZERO, T::NAN, T::INFINITY, T::NEG_INFINITY] {
        let r = ricemath_roots::attach_derivative(T::ONE, res, slope);
        assert!(r.is_none(), "slope {slope}: {r:?}");
    }
    let ok = ricemath_roots::attach_derivative(T::ONE, res, t(2.0));
    assert!(ok.is_some());
}

#[test]
fn attach_derivative_refuses_a_bad_slope() {
    // D3.17: given slope 0 or not finite, when attach_derivative runs, then None.
    attach_none::<f64>();
    attach_none::<f32>();
}

/// xorshift64 state step.
fn next(s: &mut u64) -> u64 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    *s
}

fn fuzz<T: Float>(cases: u32) {
    let mut s = 0x9e37_79b9_7f4a_7c15_u64;
    let pick = |s: &mut u64| -> T {
        let r = next(s);
        match r % 8 {
            0 => T::NAN,
            1 => [T::INFINITY, T::NEG_INFINITY, T::MAX, -T::MAX][(r >> 8) as usize % 4],
            2 => T::from_bits_u64(r >> 3),
            3 => {
                T::MIN_POSITIVE
                    * T::EPSILON
                    * t(f64::from(u8::try_from((r >> 8) & 0xff).unwrap_or(0)))
            }
            _ => t(f64::from(u16::try_from((r >> 8) & 0xffff).unwrap_or(0)) / 256.0 - 128.0),
        }
    };
    for _ in 0..cases {
        let (a, b, x0) = (pick(&mut s), pick(&mut s), pick(&mut s));
        let (c0, c1) = (pick(&mut s), pick(&mut s));
        let mut o = Options::<T>::default();
        let r = next(&mut s);
        if r % 4 == 0 {
            o.xtol = pick(&mut s);
        }
        if r % 5 == 0 {
            o.rtol = pick(&mut s);
        }
        o.max_iter = [0, 1, 3, 100, u32::MAX][(r >> 8) as usize % 5].min(200);
        let g = move |x: T| {
            (
                x * x * x + c1 * x - c0,
                t::<T>(3.0) * x * x + c1,
                t::<T>(6.0) * x,
            )
        };
        let run = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| {
            let _ = eight(&g, a, b, x0, &o);
            let _ = expand_bracket(|x| g(x).0, a, b, t(2.0), 50);
        }));
        assert!(
            run.is_ok(),
            "panic: a {a} b {b} x0 {x0} c0 {c0} c1 {c1} {o:?}"
        );
    }
}

#[test]
fn no_solver_panics_on_random_inputs() {
    // D3.18: given 10^5 random brackets, options and closures, when solved, then no panic.
    fuzz::<f64>(50_000);
    fuzz::<f32>(50_000);
}

/// A function that gives f, f' and f'' at x.
type Fdd<T> = Box<dyn Fn(T) -> (T, T, T)>;

/// Smooth problems with a sign change: function, bracket and an x0 inside.
fn smooth<T: Float + 'static>() -> Vec<(Fdd<T>, f64, f64, f64)> {
    let e = |x: T| (x.exp() - t(2.5), x.exp(), x.exp());
    let s = |x: T| (x.sin(), x.cos(), -x.sin());
    vec![
        (Box::new(e), -3.0, 4.0, 1.5),
        (Box::new(cubic::<T>(0.37)), 0.11, 1.9, 1.0),
        (Box::new(s), 2.0, 4.0, 3.0),
        (Box::new(cubic::<T>(-5.0)), -3.0, 1.0, -1.5),
    ]
}

fn monotone<T: Float + 'static>() {
    let o = Options::<T>::default();
    for (g, a, b, x0) in smooth::<T>() {
        for (name, r, _) in eight(&*g, t(a), t(b), t(x0), &o) {
            let ok = matches!(&r, Ok(r) if t::<T>(a) <= r.bracket.0 && r.bracket.1 <= t(b)
                && (r.stop == Stop::ExactZero
                    || g(r.bracket.0).0.to_f64() * g(r.bracket.1).0.to_f64() <= 0.0));
            assert!(ok, "{name} [{a}, {b}]: {r:?}");
        }
    }
}

#[test]
fn final_bracket_is_inside_and_holds_the_sign_change() {
    // D4.4: given smooth problems, when solved, then the bracket is inside the start and changes sign.
    monotone::<f64>();
    monotone::<f32>();
}

fn symmetry<T: Float + 'static>() {
    let o = Options::<T>::default();
    for (g, a, b, x0) in smooth::<T>() {
        let odd = |x: T| {
            let v = g(-x);
            (-v.0, v.1, -v.2)
        };
        let neg = |x: T| {
            let v = g(x);
            (-v.0, -v.1, -v.2)
        };
        let base = eight(&*g, t(a), t(b), t(x0), &o);
        let odd = eight(&odd, t(-b), t(-a), t(-x0), &o);
        let neg = eight(&neg, t(a), t(b), t(x0), &o);
        for ((p, q), r) in base.iter().zip(&odd).zip(&neg) {
            let (Ok(p1), Ok(q1), Ok(r1)) = (&p.1, &q.1, &r.1) else {
                panic!("{}: {:?} {:?} {:?}", p.0, p.1, q.1, r.1);
            };
            let w = |r: &Root<T>| r.bracket.1.to_f64() - r.bracket.0.to_f64();
            let x = p1.root.to_f64();
            let tol = w(p1) + 2.0 * ulp::<T>(x);
            assert!(
                (x + q1.root.to_f64()).abs() <= tol + w(q1),
                "{} odd: {p1:?} {q1:?}",
                p.0
            );
            assert!(
                (x - r1.root.to_f64()).abs() <= tol + w(r1),
                "{} sign: {p1:?} {r1:?}",
                p.0
            );
            if p.0 == "bisect" {
                assert_eq!(x.to_bits(), r1.root.to_f64().to_bits(), "bisect sign bits");
            }
        }
    }
}

#[test]
fn odd_and_sign_symmetry_keep_the_root() {
    // D4.6, D4.7: given -f(-x) on [-b, -a] or -f, when solved, then -root or root within tolerance.
    symmetry::<f64>();
    symmetry::<f32>();
}

fn tighter<T: Float>() {
    let g = |x: T| (x * x - t(2.0), t::<T>(2.0) * x, t::<T>(2.0));
    let root = libm::sqrt(2.0);
    let mut prev: Vec<f64> = Vec::new();
    let mut xtol = 1e-3;
    while xtol >= T::EPSILON.to_f64() * 1e-3 {
        let mut o = Options::<T>::default();
        o.xtol = t(xtol);
        let errs: Vec<f64> = eight(&g, T::ZERO, t(3.0), t(1.0), &o)
            .into_iter()
            .map(|(n, r, _)| {
                (r.unwrap_or_else(|e| panic!("{n}: {e:?}")).root.to_f64() - root).abs()
            })
            .collect();
        for (k, (e, p)) in errs.iter().zip(&prev).enumerate() {
            assert!(
                *e <= p + 2.0 * ulp::<T>(root),
                "solver {k} xtol {xtol}: {e} > {p}"
            );
        }
        prev = errs;
        xtol /= 10.0;
    }
}

#[test]
fn tighter_tolerance_is_never_worse() {
    // D4.8: given f = x*x - 2, when xtol shrinks by 10, then the error grows by at most 2 ulp.
    tighter::<f64>();
    tighter::<f32>();
}

#[test]
fn next_up_and_next_down_round_trip() {
    // D4.10: given f32 bit patterns (stride 251) and random f64, then next_up(next_down(x)) == x.
    for bits in (0..=u32::MAX).step_by(251) {
        let x = f32::from_bits(bits);
        if x.is_finite() {
            assert_eq!(x.next_down().next_up(), x, "{x:e}");
        }
    }
    let mut s = 0x1234_5678_9abc_def1_u64;
    for _ in 0..1_000_000 {
        let x = f64::from_bits(next(&mut s));
        if x.is_finite() {
            assert_eq!(Float::next_up(Float::next_down(x)), x, "{x:e}");
        }
    }
    for x in [
        f64::MAX,
        -f64::MAX,
        f64::MIN_POSITIVE * f64::EPSILON,
        0.0,
        -0.0,
    ] {
        assert_eq!(Float::next_up(Float::next_down(x)), x, "{x:e}");
    }
}

fn batch_lanes<T: Float + ricemath_roots::BatchFloat>() {
    let o = Options::<T>::default();
    let f = |x: T| x * x * x - t(0.37);
    let a: Vec<T> = [0.11, 1.9, -1.0, 2.0, 0.0, 0.5, 0.7]
        .into_iter()
        .map(t)
        .collect();
    let b: Vec<T> = [1.9, 0.11, 1.0, 3.0, 0.37, 0.8, 0.72]
        .into_iter()
        .map(t)
        .collect();
    let fb = |_: usize, x: &[T], v: &mut [T]| v.iter_mut().zip(x).for_each(|(v, x)| *v = f(*x));
    let key = |r: &Res<T>| match r {
        Ok(r) => format!(
            "{} {} {:?}",
            r.root.to_bits_u64(),
            r.value.to_bits_u64(),
            r.stop
        ),
        Err(e) => format!("{e:?}"),
    };
    let mut out = vec![Err(Error::InvalidInput { reason: "unset" }); a.len()];
    ricemath_roots::batch::bisect_batch(fb, &a, &b, &o, &mut out)
        .unwrap_or_else(|e| panic!("{e:?}"));
    for k in 0..a.len() {
        assert_eq!(
            key(&out[k]),
            key(&bisect(f, a[k], b[k], &o)),
            "bisect lane {k}"
        );
    }
    ricemath_roots::batch::chandrupatla_batch(fb, &a, &b, &o, &mut out)
        .unwrap_or_else(|e| panic!("{e:?}"));
    for k in 0..a.len() {
        assert_eq!(
            key(&out[k]),
            key(&chandrupatla(f, a[k], b[k], &o)),
            "chandrupatla lane {k}"
        );
    }
}

#[test]
fn batch_lanes_equal_the_scalar_solvers() {
    // D4.12: given 7 lanes, when solved in a batch, then each lane has the scalar bits.
    batch_lanes::<f64>();
    batch_lanes::<f32>();
}

// ---- SVERIF R2 fix 1: the crate statements of F4 that were still SKIPPED. ----

/// The catalog problem of a fresh or fixture row.
fn problem_of(row: &Row) -> Problem {
    let fam = catalog()
        .into_iter()
        .find(|p| p.family.name() == row.family);
    let fam = fam.unwrap_or_else(|| panic!("{}: family not in the catalog", row.id));
    Problem {
        id: row.id.clone(),
        family: fam.family,
        params: row.params.clone(),
        a: row.a,
        b: row.b,
        x0: row.x0,
    }
}

/// Value, first and second derivative of a catalog problem in `T` (computed in f64, rounded).
fn in_type<T: Float>(p: &Problem) -> impl Fn(T) -> (T, T, T) + '_ {
    let n = |d: Option<f64>| t(d.unwrap_or(f64::NAN));
    move |x: T| (t(p.f(x.to_f64())), n(p.d1(x.to_f64())), n(p.d2(x.to_f64())))
}

/// `x0` of the row if it is inside the bracket, else the midpoint.
fn start_of<T: Float>(row: &Row, a: T, b: T) -> T {
    row.x0
        .map(T::from_f64)
        .filter(|x| a.min(b) <= *x && *x <= a.max(b))
        .unwrap_or(a * T::HALF + b * T::HALF)
}

/// The scipy `newton` log of `method` (`newton` or `halley`) of the fresh point file: the row
/// id, then the iterates and the values of f, f' and f'' that scipy sees at them, in order.
fn scipy_iterates(method: &str) -> Vec<(String, [Vec<f64>; 4])> {
    let text = std::fs::read_to_string(FRESH).unwrap_or_default();
    text.lines()
        .filter(|l| l.starts_with(&format!("{method}\t")))
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            let col = |i: usize| -> Vec<f64> {
                let v = f.get(i).copied().unwrap_or("").split(',');
                v.filter_map(|s| s.parse::<f64>().ok()).collect()
            };
            (f[1].to_string(), [col(2), col(3), col(4), col(5)])
        })
        .collect()
}

/// The scipy `newton` step from `x` with the values `f`, `d1` and `d2` (`d2` only for halley),
/// in the order of operations of scipy.
fn scipy_step(halley: bool, x: f64, f: f64, d1: f64, d2: f64) -> f64 {
    let mut step = f / d1;
    if halley {
        let adj = step * d2 / d1 / 2.0;
        if adj.abs() < 1.0 {
            step /= 1.0 - adj;
        }
    }
    x - step
}

/// F13: scipy's f'' of aps02 and aps09 is not the derivative of f (the catalog f'' is, see
/// tests/common/mod.rs), so f'' apart in bits on these rows is a known reason, not a fault.
fn f2_differs_by_design(id: &str, ours: f64, theirs: f64) -> bool {
    ours.to_bits() != theirs.to_bits() && (id.starts_with("aps.02.") || id.starts_with("aps.09."))
}

/// Compares the crate iterates with the scipy iterates; returns (matched steps, safeguard steps).
/// Follows the scipy iterates of `method`; returns the counts of steps equal to scipy, of runs
/// that end in a safeguard step and of runs that end where the catalog function values (libm
/// `pow` and friends) differ in bits from the numpy values scipy saw (finding F11).
fn follow_scipy(method: &str) -> (usize, usize, usize) {
    let rows = fresh_rows("f64");
    let logs = scipy_iterates(method);
    assert!(logs.len() >= 50, "{method}: {} logged rows", logs.len());
    let o = Options::<f64>::default();
    let hal = method == "halley";
    let (mut matched, mut guarded, mut own, mut fails) = (0, 0, 0, Vec::new());
    for (id, [want, sf, sd1, sd2]) in &logs {
        let row = rows.iter().find(|r| &r.id == id);
        let (Some(row), Some(x0)) = (row, row.and_then(|r| r.x0)) else {
            fails.push(format!("{id}: no fresh row with x0"));
            continue;
        };
        let p = problem_of(row);
        let seen = core::cell::RefCell::new(Vec::new());
        let g = |x: f64| {
            let v = in_type::<f64>(&p)(x);
            seen.borrow_mut().push((x, v.0, v.1, v.2));
            v
        };
        let g2 = |x| {
            let (v, d, _) = g(x);
            (v, d)
        };
        let _ = if method == "newton" {
            newton(g2, row.a, row.b, x0, &o)
        } else {
            halley(g, row.a, row.b, x0, &o)
        };
        let seen = seen.into_inner();
        if seen.len() < 3 {
            continue;
        }
        let ((xa, fa, ..), (xb, fb, ..)) = (seen[0], seen[1]);
        let (mut lo, mut hi, mut flo) = if xa <= xb { (xa, xb, fa) } else { (xb, xa, fb) };
        for (k, &(x, fx, ..)) in seen[2..].iter().enumerate() {
            let Some(&s) = want.get(k) else { break };
            // The values scipy saw at its previous iterate, and the crate values there.
            let prev = k.checked_sub(1).map(|j| {
                let theirs = [sf.get(j), sd1.get(j), sd2.get(j).or(Some(&0.0))];
                (seen[2 + j], theirs.map(|v| v.copied().unwrap_or(f64::NAN)))
            });
            if (x - s).abs() <= 4.0 * ulp::<f64>(s) {
                matched += 1;
            } else if (x - (lo * 0.5 + hi * 0.5)).abs() <= 2.0 * ulp::<f64>(x) {
                guarded += 1;
                break;
            } else if let Some(((px, pf, pd1, pd2), [qf, qd1, qd2])) =
                prev.filter(|((_, pf, pd1, pd2), [qf, qd1, qd2])| {
                    let d2_differs = hal && pd2.to_bits() != qd2.to_bits();
                    pf.to_bits() != qf.to_bits() || pd1.to_bits() != qd1.to_bits() || d2_differs
                })
            {
                // F11: the catalog function values differ from the numpy values, so the scipy
                // iterate is not the reference. The crate step must be the scipy step from the
                // values the crate sees; the run ends there, as the paths now differ.
                let e = scipy_step(hal, px, pf, pd1, pd2);
                if (x - e).abs() <= 4.0 * ulp::<f64>(e) {
                    own += usize::from(!f2_differs_by_design(id, pd2, qd2));
                    break;
                }
                fails.push(format!(
                    "{method} {id} step {k}: crate {x:e}, scipy step {e:e} from the crate values \
                     f {pf:e} d1 {pd1:e} (numpy f {qf:e} d1 {qd1:e} d2 {qd2:e})"
                ));
                break;
            } else {
                fails.push(format!("{method} {id} step {k}: crate {x:e}, scipy {s:e}"));
                break;
            }
            if (flo < 0.0) == (fx < 0.0) {
                lo = x;
                flo = fx;
            } else {
                hi = x;
            }
        }
    }
    no_fails(&fails);
    assert!(matched > logs.len(), "{method}: {matched} steps");
    // A run that leaves scipy because of the function values is rare; most runs must follow it.
    assert!(
        own * 10 < logs.len(),
        "{method}: {own} runs end on function values"
    );
    (matched, guarded, own)
}

#[test]
fn newton_follows_the_scipy_iterates() {
    // D2.9 for newton (F11 closed): given the scipy newton iterates of the fresh f64 rows, when
    // newton runs from the same x0, then each step is the scipy step within 4 ulp, or the
    // safeguard midpoint, or the scipy step from the catalog values where they differ in bits.
    let (m, g, own) = follow_scipy("newton");
    eprintln!("newton: {m} steps equal scipy, {g} safeguard ends, {own} function-value ends");
}

#[test]
fn newton_and_halley_follow_the_scipy_iterates() {
    // D2.9: given the scipy newton iterates of the fresh f64 rows (tools/sverif/fresh_points.py),
    // when newton and halley run from the same x0, then each step is the scipy step within 4 ulp
    // until the safeguard takes the bisection midpoint. Where the catalog f, f' or f'' (libm)
    // differ in bits from the numpy values scipy saw, the step is the scipy step from the crate
    // values within 4 ulp, and the run ends (F11: aps.12.11.dense1, f at x0 is 8 ulp apart).
    for method in ["newton", "halley"] {
        let (m, g, own) = follow_scipy(method);
        eprintln!(
            "{method}: {m} steps equal scipy, {g} runs end in a safeguard step, {own} runs end \
             on differing function values"
        );
    }
}

// D2.10 (itp at most B + 1 counted evaluations on every fresh row) is checked by `fresh` above:
// fresh_points_f64_meet_routes_o_x_p and fresh_points_f32_meet_routes_o_x_p.

fn closed_forms<T: Float>() {
    use num_core::Dual;
    use ricemath_roots::implicit::attach_derivative;
    let mut s = 0x2545_f491_4f6c_dd1d_u64;
    // A 32-bit draw in [0, 1): an exact u32, so that no lossy cast occurs.
    let mut unit = || f64::from(u32::try_from(next(&mut s) >> 32).unwrap_or(0)) / 4_294_967_296.0;
    let p_of = |v: T| Dual::<T, 1>::variable(v, 0).unwrap_or(Dual::constant(T::NAN));
    for _ in 0..2000 {
        // x^2 - p, exp(x) - p and x^3 - p = 0: dx/dp = 1/(2x), 1/p and 1/(3x^2).
        let x: T = t(0.05 + 20.0 * unit());
        let y: T = t(-5.0 + 10.0 * unit());
        let z: T = t(0.05 + 20.0 * unit());
        let (cx, ez, cz, zf) = (
            Dual::<T, 1>::constant(x),
            y.exp(),
            Dual::constant(z),
            z.to_f64(),
        );
        let cases = [
            (x, cx * cx - p_of(x * x), t::<T>(2.0) * x, 2.0 * x.to_f64()),
            (y, Dual::constant(ez) - p_of(ez), ez, ez.to_f64()),
            (
                z,
                cz * cz * cz - p_of(z * z * z),
                t::<T>(3.0) * z * z,
                3.0 * zf * zf,
            ),
        ];
        for (x, residual, slope, inv) in cases {
            let d = attach_derivative(x, residual, slope);
            let ok = |d: Dual<T, 1>| {
                (d.parts()[0].to_f64() - 1.0 / inv).abs() <= 2.0 * ulp::<T>(1.0 / inv)
            };
            assert!(d.is_some_and(ok), "x {x}, slope {slope}: {d:?}");
        }
    }
}

#[test]
fn attach_derivative_meets_the_closed_forms() {
    // D2.12: given 2000 fresh x per family, when attach_derivative runs, then dx/dp is within
    // 2 ulp of 1/(2x), 1/p and 1/(3x^2).
    closed_forms::<f64>();
    closed_forms::<f32>();
}

/// Appends every `.rs` file under `dir` to `out`.
fn rust_files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = e.path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|x| x == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn no_std_float_call_outside_the_float_impl() {
    // D2.13: given src/, when it is read, then no line calls a std float function by path
    // (`f64::sqrt(`) or on a typed literal (`2.0_f64.sqrt()`), and the crate is `no_std` without
    // the feature `std`; transcendental math goes through `Float` (libm).
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rust_files(&dir, &mut files);
    assert!(files.len() >= 10, "{} files", files.len());
    let names = [
        "sqrt", "cbrt", "powf", "powi", "exp", "exp2", "exp_m1", "ln", "ln_1p", "log", "log2",
        "log10", "sin", "cos", "tan", "atan", "atan2", "sinh", "cosh", "tanh", "hypot", "mul_add",
    ];
    let pats: Vec<String> = ["f32", "f64"]
        .iter()
        .flat_map(|ty| names.map(|n| [format!("{ty}::{n}("), format!("_{ty}.{n}(")]))
        .flatten()
        .collect();
    let mut hits = Vec::new();
    for file in &files {
        let text = std::fs::read_to_string(file).unwrap_or_default();
        for (i, line) in text.lines().enumerate() {
            let code = line.split("//").next().unwrap_or("");
            if pats.iter().any(|c| code.contains(c.as_str())) {
                hits.push(format!("{}:{}: {line}", file.display(), i + 1));
            }
        }
    }
    assert!(hits.is_empty(), "std float calls:\n{}", hits.join("\n"));
    let lib = std::fs::read_to_string(dir.join("lib.rs")).unwrap_or_default();
    assert!(lib.contains("#![cfg_attr(not(feature = \"std\"), no_std)]"));
}

/// Rows of an f64 file whose id has no row in the f32 file: the R9 drops (pole or overflow).
fn dropped_in_f32() -> Vec<Row> {
    let pairs = [
        (
            read_fixture("problems.tsv"),
            read_fixture("problems_f32.tsv"),
        ),
        (fresh_rows("f64"), fresh_rows("f32")),
    ];
    let keep = |(wide, narrow): (Vec<Row>, Vec<Row>)| {
        wide.into_iter()
            .filter(move |r| !narrow.iter().any(|q| q.id == r.id))
    };
    pairs.into_iter().flat_map(keep).collect()
}

#[test]
fn f32_pole_and_overflow_rows_give_no_wrong_ok() {
    // D3.15: given the rows that f64 keeps and f32 drops (R9), when the 8 solvers run in f32,
    // then each gives NonFiniteValue or NoSignChange, or an Ok whose bracket holds the f64 root.
    let rows = dropped_in_f32();
    assert_ne!(rows.len(), 0);
    let o = Options::<f32>::default();
    let mut fails = Vec::new();
    let mut kinds = std::collections::BTreeMap::new();
    for row in &rows {
        for (name, r, _) in paired(&o, row) {
            *kinds.entry(variant(&r)).or_insert(0) += 1;
            let slack = row.halfwidth + 2.0 * ulp::<f32>(row.root);
            let ok = match &r {
                Ok(x) => {
                    x.bracket.0.to_f64() - slack <= row.root
                        && row.root <= x.bracket.1.to_f64() + slack
                }
                Err(_) => matches!(variant(&r), "NonFiniteValue" | "NoSignChange"),
            };
            if !ok {
                fails.push(format!("{name} {}: {r:?}, root {:e}", row.id, row.root));
            }
        }
    }
    eprintln!("{} dropped rows: {kinds:?}", rows.len());
    no_fails(&fails);
}

/// The name of the outcome of a run.
fn variant<T: Float, R>(r: &Result<R, Error<T>>) -> &'static str {
    match r {
        Ok(_) => "Ok",
        Err(Error::InvalidInput { .. }) => "InvalidInput",
        Err(Error::NoSignChange { .. }) => "NoSignChange",
        Err(Error::NonFiniteValue { .. }) => "NonFiniteValue",
        Err(Error::IterationLimit { .. }) => "IterationLimit",
        Err(_) => "other",
    }
}

fn error_table<T: Float>() {
    let o = Options::<T>::default();
    let mut one = o;
    one.max_iter = 1;
    let (a, b) = (t::<T>(-1.0), t::<T>(2.0));
    let cub = cubic::<T>(2.0);
    let flat = |_x: T| (T::ONE, T::ONE, T::ZERO);
    let bad = |x: T| {
        let v = if x == a || x == b { x } else { T::NAN };
        (v, T::ONE, T::ZERO)
    };
    let cells: [(&str, Vec<Run<T>>); 4] = [
        ("InvalidInput", eight(&cub, T::NAN, b, t(0.5), &o)),
        ("NoSignChange", eight(&flat, a, b, t(0.5), &o)),
        ("NonFiniteValue", eight(&bad, a, b, t(0.5), &o)),
        (
            "IterationLimit",
            eight(&cub, T::ZERO, t(10.0), t(9.0), &one),
        ),
    ];
    for (want, runs) in &cells {
        assert_eq!(runs.len(), 8);
        for (name, r, _) in runs {
            assert_eq!(variant(r), *want, "{name}: {r:?}");
        }
    }
    let half = t::<T>(0.5);
    let ex =
        |g: &dyn Fn(T) -> T, a: T, steps| variant(&expand_bracket(g, a, T::ONE, t(2.0), steps));
    let spike = |x: T| [T::NAN, T::ONE][usize::from(x == half || x == T::ONE)];
    assert_eq!(ex(&|x| x, T::NAN, 10), "InvalidInput");
    assert_eq!(ex(&|_| T::ONE, half, 10), "NoSignChange");
    assert_eq!(ex(&spike, half, 10), "NonFiniteValue");
    // The documented cell: expand_bracket has no iteration limit; `max_steps` without a sign
    // change ends in NoSignChange (src/bracket.rs `# Errors`).
    assert_eq!(ex(&|x| x - t(1000.0), half, 1), "NoSignChange");
}

#[test]
fn every_error_variant_is_reachable_from_every_solver() {
    // D3.16: given one call per cell of 4 variants x 9 solvers, then each cell gives its variant;
    // expand_bracket x IterationLimit is the one documented unreachable cell (NoSignChange).
    error_table::<f64>();
    error_table::<f32>();
}

fn paired<T: Float>(o: &Options<T>, row: &Row) -> Vec<Run<T>> {
    let p = problem_of(row);
    let (a, b) = (T::from_f64(row.a), T::from_f64(row.b));
    eight(&in_type::<T>(&p), a, b, start_of(row, a, b), o)
}

#[test]
fn f32_runs_stay_within_the_f32_bound_of_the_f64_root() {
    // D4.11: given the fresh rows of both types with the same id, when the 8 solvers run in f64
    // and in f32 (f computed in f64, rounded), then the f32 root is within the f32 route O bound
    // (f32 halfwidth, bracket width, 2 ulp) of the f64 root.
    let (wide, narrow) = (fresh_rows("f64"), fresh_rows("f32"));
    let (o64, o32) = (Options::<f64>::default(), Options::<f32>::default());
    let (mut pairs, mut fails) = (0, Vec::new());
    for row in &narrow {
        let Some(w) = wide.iter().find(|r| r.id == row.id) else {
            continue;
        };
        pairs += 1;
        for ((name, r64, _), (_, r32, _)) in paired(&o64, w).into_iter().zip(paired(&o32, row)) {
            let (Ok(x64), Ok(x32)) = (&r64, &r32) else {
                fails.push(format!("{name} {}: {r64:?} / {r32:?}", row.id));
                continue;
            };
            let hw = row.halfwidth + w.halfwidth;
            let bound = spread(x32) + spread(x64) + hw + 2.0 * ulp::<f32>(x64.root);
            let d = (x32.root.to_f64() - x64.root).abs();
            if d > bound {
                fails.push(format!("{name} {}: {d:e} > {bound:e}", row.id));
            }
        }
    }
    assert!(pairs >= 50, "{pairs} pairs");
    no_fails(&fails);
}

/// The width of the final bracket, 0 for an exact zero.
fn spread<T: Float>(r: &Root<T>) -> f64 {
    let w = r.bracket.1.to_f64() - r.bracket.0.to_f64();
    if r.stop == Stop::ExactZero { 0.0 } else { w }
}

fn no_fails(f: &[String]) {
    assert!(f.is_empty(), "{} failures:\n{}", f.len(), f.join("\n"));
}

/// Reads a file of a binding, relative to the repository root.
fn binding_file(path: &str) -> String {
    let full = format!("{}/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&full).unwrap_or_else(|e| panic!("{full}: {e}"))
}

/// The 9 solver names of the bindings, in the snake case of C and Python.
const SOLVERS: [&str; 9] = [
    "bisect",
    "brent",
    "toms748",
    "chandrupatla",
    "itp",
    "ridders",
    "newton",
    "halley",
    "expand_bracket",
];

/// Names in `text` that start with `prefix` and end before a char that is not a word char.
fn names_after(text: &str, prefix: &str) -> std::collections::BTreeSet<String> {
    text.lines()
        .filter_map(|l| l.strip_prefix(prefix))
        .map(|rest| {
            rest.chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect::<String>()
        })
        .filter(|n| !n.is_empty())
        .collect()
}

/// The names of D5 that are not in `have`.
fn missing<'a>(want: &[&'a str], have: &std::collections::BTreeSet<String>) -> Vec<&'a str> {
    want.iter()
        .copied()
        .filter(|n| !have.contains(*n))
        .collect()
}

#[test]
fn c_header_has_the_40_functions_of_d5_1() {
    // D5.1: given the C header, when its function names are read, then they are the 40 of D5.1.
    let h = binding_file("capi/include/ricemath_roots.h");
    let mut have = names_after(&h, "int32_t rm_roots_");
    have.extend(names_after(&h, "const char *rm_roots_"));
    have.extend(names_after(&h, "rm_roots_options rm_roots_"));
    let mut want = Vec::new();
    for s in SOLVERS {
        for t in ["", "_f32"] {
            want.push(format!("{s}{t}"));
            want.push(format!("{s}_detail{t}"));
        }
    }
    for n in [
        "options_default",
        "options_default_f32",
        "status_name",
        "version",
    ] {
        want.push(n.to_string());
    }
    let want: Vec<&str> = want.iter().map(String::as_str).collect();
    assert_eq!(missing(&want, &have), Vec::<&str>::new());
    assert_eq!(want.len(), 40);
}

#[test]
fn wasm_types_list_the_solvers_of_d5_5() {
    // D5.5: given wasm/js/roots.d.ts, when the Solvers keys are read, then they are the 10 of D5.5.
    let d = binding_file("wasm/js/roots.d.ts");
    let start = d
        .find("export interface Solvers {")
        .expect("Solvers interface");
    let body = &d[start..start + d[start..].find('}').expect("end of Solvers")];
    let have = names_after(body, "  ");
    let want = [
        "defaults",
        "bisect",
        "brent",
        "toms748",
        "chandrupatla",
        "itp",
        "ridders",
        "newton",
        "halley",
        "expandBracket",
    ];
    assert_eq!(missing(&want, &have), Vec::<&str>::new());
    assert_eq!(have.len(), want.len());
    assert!(d.contains("  version: string;"));
    assert!(d.contains("export declare function load("));
    assert!(d.contains("  f64: Solvers;") && d.contains("  f32: Solvers;"));
}

#[test]
fn go_packages_have_the_names_of_d5_8_and_d5_11() {
    // D5.8, D5.11: given go/*.go and go/cgo/rootscgo.go, when the exported names are read, then
    // each name of D5.8 and the 18 functions of D5.11 are there, and go.mod has no require.
    let files = [
        "roots.go",
        "bisect.go",
        "brent.go",
        "toms748.go",
        "chandrupatla.go",
        "itp.go",
        "ridders.go",
        "newton.go",
        "bracket.go",
        "errors.go",
    ];
    let mut have = std::collections::BTreeSet::new();
    for f in files {
        let text = binding_file(&format!("go/{f}"));
        have.extend(names_after(&text, "func "));
        have.extend(names_after(&text, "type "));
    }
    let go = [
        "Bisect",
        "Brent",
        "TOMS748",
        "Chandrupatla",
        "ITP",
        "Ridders",
        "Newton",
        "Halley",
        "ExpandBracket",
        "DefaultOptions",
        "Float",
        "Options",
        "Stop",
        "Root",
        "Bracket",
        "NoSignChangeError",
        "NonFiniteValueError",
        "InvalidInputError",
        "IterationLimitError",
    ];
    assert_eq!(missing(&go, &have), Vec::<&str>::new());
    assert!(!binding_file("go/go.mod").contains("require"));
    let cgo = names_after(&binding_file("go/cgo/rootscgo.go"), "func ");
    let mut want: Vec<String> = go[..9].iter().map(|n| (*n).to_string()).collect();
    want.extend(go[..9].iter().map(|n| format!("{n}F32")));
    let want: Vec<&str> = want.iter().map(String::as_str).collect();
    assert_eq!(missing(&want, &cgo), Vec::<&str>::new());
    assert_eq!(want.len(), 18);
}

/// The 24 names of D5.12 (functions with `_f32`, `default_options(_f32)` and the 4 types).
fn python_names() -> Vec<String> {
    let mut want = Vec::new();
    for s in SOLVERS.iter().chain(&["default_options"]) {
        want.push((*s).to_string());
        want.push(format!("{s}_f32"));
    }
    for n in ["Options", "Root", "Bracket", "Stop"] {
        want.push(n.to_string());
    }
    want
}

#[test]
fn python_ctypes_exports_the_names_of_d5_12_and_d5_13() {
    // D5.12, D5.13: given python/pyrmathroots, when `__all__` and the stub are read, then each name
    // of D5.12 and each error class of D5.13 is exported and declared.
    let init = binding_file("python/pyrmathroots/__init__.py");
    let all = &init[init.find("__all__ = [").expect("__all__")..];
    let all = &all[..all.find(']').expect("end of __all__")];
    let have: std::collections::BTreeSet<String> = all
        .split('"')
        .skip(1)
        .step_by(2)
        .map(str::to_string)
        .collect();
    let stub = binding_file("python/pyrmathroots/__init__.pyi");
    let mut declared = names_after(&stub, "def ");
    declared.extend(names_after(&stub, "class "));
    let mut want = python_names();
    want.extend(
        [
            "RootsError",
            "NoSignChangeError",
            "NonFiniteValueError",
            "InvalidInputError",
            "IterationLimitError",
            "LibraryNotFoundError",
        ]
        .map(str::to_string),
    );
    let want: Vec<&str> = want.iter().map(String::as_str).collect();
    assert_eq!(want.len(), 30);
    assert_eq!(missing(&want, &have), Vec::<&str>::new());
    assert_eq!(missing(&want, &declared), Vec::<&str>::new());
}

#[test]
fn pyo3_stub_declares_the_names_of_d5_14() {
    // D5.14: given python/pyrmathroots/_native_pyo3.pyi, when its names are read, then the 24 names
    // of D5.12, the 5 batch names and the 4 error classes are declared.
    let stub = binding_file("python/pyrmathroots/_native_pyo3.pyi");
    let mut have = names_after(&stub, "def ");
    have.extend(names_after(&stub, "class "));
    let mut want = python_names();
    want.extend(
        [
            "bisect_batch",
            "bisect_batch_f32",
            "chandrupatla_batch",
            "chandrupatla_batch_f32",
            "batch_kernel",
            "LengthMismatchError",
            "RootsError",
            "NoSignChangeError",
            "NonFiniteValueError",
            "InvalidInputError",
            "IterationLimitError",
        ]
        .map(str::to_string),
    );
    let want: Vec<&str> = want.iter().map(String::as_str).collect();
    assert_eq!(missing(&want, &have), Vec::<&str>::new());
}

#[test]
fn wasm_catalog_exports_are_feature_gated() {
    // D5.7: given wasm/src/lib.rs, when each `rm_roots_wasm_catalog_` export is read, then a
    // `#[cfg(feature = "catalog")]` line comes before it, so the release build has none.
    let src = binding_file("wasm/src/lib.rs");
    let lines: Vec<&str> = src.lines().collect();
    let mut seen = 0;
    for (i, l) in lines.iter().enumerate() {
        if l.contains("fn rm_roots_wasm_catalog_") {
            seen += 1;
            let before = lines[i.saturating_sub(3)..i].join("\n");
            assert!(before.contains("#[cfg(feature = \"catalog\")]"), "{l}");
        }
    }
    assert!(seen > 0);
}

// ---------------------------------------------------------------------------------------------
// Scope added since 2026-12-09 (docs/sverif/dod.md, section "Scope added since 2026-12-09"):
// polynomial, Sturm and system functions on the fresh points of the new kinds.
// ---------------------------------------------------------------------------------------------

use ricemath_roots::polynomial::{
    Complex, cubic_roots, polynomial_root_errors, polynomial_roots, polynomial_roots_work_len,
    quadratic_roots,
};
use ricemath_roots::sturm::{
    RefinedRoot, SturmError, count_negative_roots, count_positive_roots, count_real_roots,
    count_real_roots_in, count_real_roots_in_rational, count_real_roots_rational,
    has_multiple_root, isolate_real_roots, real_roots, refine_real_roots, root_bound, sign_changes,
    square_free_part, sturm_sequence,
};
use ricemath_roots::system::{
    SystemOptions, SystemStop, solve_system, solve_system_with_jacobian, work_len,
};

/// The rows of one new kind, each as its tab-separated fields (kind removed).
fn kind_rows(kind: &str) -> Vec<Vec<String>> {
    let text = std::fs::read_to_string(FRESH).unwrap_or_default();
    let key = format!("{kind}\t");
    text.lines()
        .filter(|l| l.starts_with(&key))
        .map(|l| l.split('\t').skip(1).map(str::to_string).collect())
        .collect()
}

fn floats(s: &str) -> Vec<f64> {
    s.split(',')
        .map(|v| v.parse().unwrap_or(f64::NAN))
        .collect()
}

fn ints(s: &str) -> Vec<i64> {
    s.split(',').map(|v| v.parse().unwrap_or(0)).collect()
}

fn complex_list(s: &str) -> Vec<(f64, f64)> {
    s.split(';')
        .map(|z| {
            let (re, im) = z.split_once(':').unwrap_or(("nan", "nan"));
            (
                re.parse().unwrap_or(f64::NAN),
                im.parse().unwrap_or(f64::NAN),
            )
        })
        .collect()
}

/// Matches each oracle root with the nearest unused crate root; returns the failures.
fn match_roots(
    id: &str,
    got: &[(f64, f64)],
    want: &[(f64, f64)],
    tol: &[f64],
    eps: f64,
) -> Vec<String> {
    let mut used = vec![false; got.len()];
    let mut fails = Vec::new();
    if got.len() != want.len() {
        return vec![format!("{id}: {} roots, want {}", got.len(), want.len())];
    }
    for (k, w) in want.iter().enumerate() {
        let dist = |g: &(f64, f64)| (g.0 - w.0).hypot(g.1 - w.1);
        let best = (0..got.len())
            .filter(|&j| !used[j])
            .min_by(|&p, &q| dist(&got[p]).total_cmp(&dist(&got[q])));
        let Some(j) = best else { continue };
        used[j] = true;
        let allowed = tol[k].max(4.0 * eps * w.0.hypot(w.1));
        if dist(&got[j]).is_nan() || dist(&got[j]) > allowed {
            fails.push(format!(
                "{id}: root {k} {:?} want {w:?} err {:e} > {allowed:e}",
                got[j],
                dist(&got[j])
            ));
        }
    }
    fails
}

fn small<T: Float>(c: &[f64]) -> Result<Vec<(f64, f64)>, String> {
    let t: Vec<T> = c.iter().map(|&v| T::from_f64(v)).collect();
    let (re, im): (Vec<T>, Vec<T>) = match c.len() {
        3 => quadratic_roots(t[2], t[1], t[0]).map(|r| (r.re.to_vec(), r.im.to_vec())),
        _ => cubic_roots(t[3], t[2], t[1], t[0]).map(|r| (r.re.to_vec(), r.im.to_vec())),
    }
    .map_err(|e| format!("{e:?}"))?;
    Ok(re
        .iter()
        .zip(&im)
        .map(|(a, b)| (a.to_f64(), b.to_f64()))
        .collect())
}

/// D2.14, D4.13: closed forms against mpmath, conjugate pairs with the same bits.
fn closed_form_rows(kind: &str, listed: &[&str], want_listed: bool) {
    let mut fails = Vec::new();
    for r in kind_rows(kind) {
        if listed.contains(&r[1].as_str()) != want_listed {
            continue;
        }
        let (id, c) = (&r[1], floats(&r[2]));
        let want = complex_list(&r[3]);
        let tol: Vec<f64> = r[4]
            .split(';')
            .map(|v| v.parse().unwrap_or(f64::INFINITY))
            .collect();
        let f32row = r[0] == "f32";
        let got = if f32row {
            small::<f32>(&c)
        } else {
            small::<f64>(&c)
        };
        let eps = if f32row {
            f64::from(f32::EPSILON)
        } else {
            f64::EPSILON
        };
        match got {
            Err(e) => fails.push(format!("{id}: {e}")),
            Ok(g) => {
                fails.extend(match_roots(id, &g, &want, &tol, eps));
                let again = if f32row {
                    small::<f32>(&c)
                } else {
                    small::<f64>(&c)
                };
                if again.as_ref().ok() != Some(&g) {
                    fails.push(format!("{id}: second run differs"));
                }
                for (i, a) in g.iter().enumerate() {
                    if a.1 > 0.0
                        && !g.iter().any(|b| {
                            b.0.to_bits() == a.0.to_bits()
                                && b.1.partial_cmp(&-a.1) == Some(core::cmp::Ordering::Equal)
                        })
                    {
                        fails.push(format!("{id}: root {i} has no exact conjugate"));
                    }
                }
            }
        }
    }
    no_fails(&fails);
}

#[test]
fn quadratic_roots_meet_the_fresh_points() {
    assert!(kind_rows("quad").len() >= 40);
    closed_form_rows("quad", &[], false);
}

#[test]
fn cubic_roots_meet_the_fresh_points() {
    assert!(kind_rows("cubic").len() >= 40);
    closed_form_rows(
        "cubic",
        &F15.iter().chain(&F16).copied().collect::<Vec<_>>(),
        false,
    );
}

/// Fresh cubic rows with a root of a size far from the others: the small roots lose about
/// 2 to 3 digits (finding F15).
const F15: [&str; 3] = ["cubic.f64.rand5", "cubic.f64.big1", "cubic.f32.big1"];
/// A fresh f32 cubic row with b = 1e4 where the pair of small roots has the wrong imaginary part
/// (finding F16).
const F16: [&str; 1] = ["cubic.f32.big2"];

#[test]
#[ignore = "F15"]
fn cubic_roots_keep_the_small_roots_when_one_root_is_large() {
    closed_form_rows("cubic", &F15, true);
}

#[test]
#[ignore = "F16"]
fn cubic_roots_f32_keep_the_complex_pair_when_b_is_large() {
    closed_form_rows("cubic", &F16, true);
}

fn poly_run<T: Float>(c: &[T]) -> Result<(Vec<Complex<T>>, u32), Error<T>> {
    let n = c.len() - 1;
    let mut roots = vec![Complex::new(T::ZERO, T::ZERO); n];
    let mut work = vec![T::ZERO; polynomial_roots_work_len(n)];
    let sweeps = polynomial_roots(c, &mut roots, &mut work, &Options::default())?;
    Ok((roots, sweeps))
}

#[test]
fn polynomial_roots_meet_the_fresh_points_and_their_error_bounds() {
    let rows = kind_rows("poly");
    assert!(rows.len() >= 20);
    let mut fails = Vec::new();
    for r in rows {
        let (id, c) = (&r[1], floats(&r[2]));
        let want = complex_list(&r[3]);
        let tol: Vec<f64> = r[4]
            .split(';')
            .map(|v| v.parse().unwrap_or(f64::INFINITY))
            .collect();
        let Ok((roots, _)) = poly_run(&c) else {
            fails.push(format!("{id}: error"));
            continue;
        };
        let got: Vec<(f64, f64)> = roots.iter().map(|z| (z.re, z.im)).collect();
        fails.extend(match_roots(id, &got, &want, &tol, f64::EPSILON));
        // D4.13: the same bits on a second run; exact conjugates. D4.14: scaling by 2.
        let again = poly_run(&c).map(|(z, _)| z.iter().map(|z| (z.re, z.im)).collect::<Vec<_>>());
        if again.as_ref().ok() != Some(&got) {
            fails.push(format!("{id}: second run differs"));
        }
        for a in got.iter().filter(|a| a.1 > 0.0) {
            if !got.iter().any(|b| {
                b.0.to_bits() == a.0.to_bits()
                    && b.1.partial_cmp(&-a.1) == Some(core::cmp::Ordering::Equal)
            }) {
                fails.push(format!("{id}: {a:?} has no exact conjugate"));
            }
        }
        let c2: Vec<f64> = c.iter().map(|v| 2.0 * v).collect();
        if let Ok((z2, _)) = poly_run(&c2) {
            let g2: Vec<(f64, f64)> = z2.iter().map(|z| (z.re, z.im)).collect();
            fails.extend(match_roots(
                &format!("{id} x2"),
                &g2,
                &want,
                &tol,
                f64::EPSILON,
            ));
        }
        // D2.16: the bound of polynomial_root_errors covers the distance to the nearest true root.
        let mut errors = vec![0.0; roots.len()];
        if polynomial_root_errors(&c, &roots, &mut errors).is_err() {
            fails.push(format!("{id}: polynomial_root_errors failed"));
            continue;
        }
        for (z, e) in roots.iter().zip(&errors) {
            let d = want
                .iter()
                .map(|w| (z.re - w.0).hypot(z.im - w.1))
                .fold(f64::INFINITY, f64::min);
            // A bound of 0 (p(z) evaluates to exactly 0) is accepted within 64 eps of the root.
            let slack = if *e == 0.0 {
                64.0 * f64::EPSILON * z.re.hypot(z.im).max(1.0)
            } else {
                0.0
            };
            if d.is_nan() || d > *e + slack {
                fails.push(format!("{id}: distance {d:e} above the bound {e:e}"));
            }
        }
    }
    no_fails(&fails);
}

fn polynomial_invalid_input_fails() -> Vec<String> {
    for n in 1..=50usize {
        assert_eq!(polynomial_roots_work_len(n), 3 * (n + 1));
        assert_eq!(work_len(n), 2 * n * n + 11 * n);
    }
    let mut fails = Vec::new();
    let mut chk = |name: &str, bad: bool| {
        if !bad {
            fails.push(format!("{name}: not InvalidInput"));
        }
    };
    let inv = |e: Error<f64>| matches!(e, Error::InvalidInput { .. });
    chk(
        "quad a=0",
        quadratic_roots(0.0_f64, 1.0, 1.0).err().is_some_and(inv),
    );
    chk(
        "quad nan",
        quadratic_roots(1.0_f64, f64::NAN, 1.0)
            .err()
            .is_some_and(inv),
    );
    chk(
        "quad inf",
        quadratic_roots(1.0_f64, 1.0, f64::INFINITY)
            .err()
            .is_some_and(inv),
    );
    chk(
        "cubic a=0",
        cubic_roots(0.0_f64, 1.0, 1.0, 1.0).err().is_some_and(inv),
    );
    chk(
        "cubic inf",
        cubic_roots(1.0_f64, f64::NEG_INFINITY, 1.0, 1.0)
            .err()
            .is_some_and(inv),
    );
    chk("one coefficient", poly_run(&[1.0_f64]).is_err());
    let c = [2.0_f64, -3.0, 1.0];
    let mut roots = [Complex::new(0.0, 0.0); 2];
    let mut short = [0.0; 8];
    chk(
        "short work",
        polynomial_roots(&c, &mut roots, &mut short, &Options::default())
            .err()
            .is_some_and(inv),
    );
    let mut one = [Complex::new(0.0, 0.0); 1];
    let mut work = [0.0; 9];
    chk(
        "roots length",
        polynomial_roots(&c, &mut one, &mut work, &Options::default())
            .err()
            .is_some_and(inv),
    );
    chk(
        "zero leading",
        poly_run(&[1.0_f64, 2.0, 0.0]).err().is_some_and(inv),
    );
    chk(
        "nan coefficient",
        poly_run(&[f64::NAN, 2.0, 1.0]).err().is_some_and(inv),
    );
    let mut o = Options::default();
    o.max_iter = 0;
    chk(
        "max_iter 0",
        polynomial_roots(&c, &mut roots, &mut work, &o)
            .err()
            .is_some_and(inv),
    );
    let mut errs = [0.0; 1];
    chk(
        "errors length",
        polynomial_root_errors(&c, &roots, &mut errs)
            .err()
            .is_some_and(inv),
    );
    fails
}

#[test]
fn polynomial_edges_and_work_lengths() {
    let mut fails = polynomial_invalid_input_fails();
    let c = [2.0_f64, -3.0, 1.0];
    // zero roots of the low end come last and are exact (x^2 (x - 1) (x - 2)).
    match poly_run(&[0.0_f64, 0.0, 2.0, -3.0, 1.0]) {
        Ok((z, _)) => {
            if !(z[2].re == 0.0 && z[2].im == 0.0 && z[3].re == 0.0 && z[3].im == 0.0) {
                fails.push(format!(
                    "zero roots not last and exact: {:?}",
                    z.iter().map(|z| z.re).collect::<Vec<_>>()
                ));
            }
        }
        Err(e) => fails.push(format!("zero roots: {e:?}")),
    }
    // errors: exactly 0 when p(z) = 0.
    let ex = [Complex::new(1.0, 0.0), Complex::new(2.0, 0.0)];
    let mut e2 = [9.0; 2];
    if polynomial_root_errors(&c, &ex, &mut e2).is_err() || e2 != [0.0, 0.0] {
        fails.push(format!("exact roots give errors {e2:?}"));
    }
    // a repeated root: p'(z) = 0, p(z) != 0 gives an infinite bound (x^2 - 1 at 0).
    let mid = [Complex::new(0.0, 0.0), Complex::new(1.0, 0.0)];
    if polynomial_root_errors(&[-1.0, 0.0, 1.0], &mid, &mut e2).is_err() || !e2[0].is_infinite() {
        fails.push(format!("p'(z) = 0 gives {e2:?}"));
    }
    // the largest finite coefficient: x^2 + b x + 1 with b = 1e300 has roots near -b and -1/b.
    match quadratic_roots(1.0_f64, 1e300, 1.0) {
        Ok(r) => {
            let (lo, hi) = if r.re[0] < r.re[1] {
                (r.re[0], r.re[1])
            } else {
                (r.re[1], r.re[0])
            };
            if !((lo + 1e300).abs() <= 1e284 && (hi + 1e-300).abs() <= 4e-316) {
                fails.push(format!("b = 1e300 gives {lo:e}, {hi:e}"));
            }
        }
        Err(e) => fails.push(format!("b = 1e300: {e:?}")),
    }
    no_fails(&fails);
}

// ----- Sturm -----

struct Sturm {
    id: String,
    c: Vec<i64>,
    total: usize,
    pos: usize,
    neg: usize,
    multiple: bool,
    gap: f64,
    roots: Vec<f64>,
}

fn sturm_all() -> Vec<Sturm> {
    kind_rows("sturm_all")
        .into_iter()
        .map(|r| Sturm {
            id: r[0].clone(),
            c: ints(&r[1]),
            total: r[2].parse().unwrap_or(usize::MAX),
            pos: r[3].parse().unwrap_or(usize::MAX),
            neg: r[4].parse().unwrap_or(usize::MAX),
            multiple: r[5] == "1",
            gap: r[6].parse().unwrap_or(0.0),
            roots: if r[7].is_empty() {
                Vec::new()
            } else {
                r[7].split(';')
                    .map(|v| v.parse().unwrap_or(f64::NAN))
                    .collect()
            },
        })
        .collect()
}

#[test]
#[allow(clippy::too_many_lines, clippy::cognitive_complexity)] // one table-driven check list; splitting hides the order
fn sturm_counts_meet_the_fresh_points() {
    let rows = sturm_all();
    assert!(rows.len() >= 20);
    let mut fails = Vec::new();
    let mut overflowed = 0;
    for s in &rows {
        let id = &s.id;
        // The spec allows Overflow, never a wrong count: rows with coefficients above 1e12 may
        // overflow (counted, at most 6 rows).
        if s.c.iter().any(|v| v.abs() > 1_000_000_000_000)
            && count_real_roots(&s.c) == Err(SturmError::Overflow)
        {
            overflowed += 1;
            continue;
        }
        let zero = usize::from(s.c[0] == 0);
        let check =
            |name: &str, got: Result<usize, SturmError>, want: usize, fails: &mut Vec<String>| {
                if got != Ok(want) {
                    fails.push(format!("{id}: {name} {got:?}, want {want}"));
                }
            };
        check(
            "count_real_roots",
            count_real_roots(&s.c),
            s.total,
            &mut fails,
        );
        check(
            "count_positive_roots",
            count_positive_roots(&s.c),
            s.pos,
            &mut fails,
        );
        check(
            "count_negative_roots",
            count_negative_roots(&s.c),
            s.neg,
            &mut fails,
        );
        if s.pos + s.neg + zero != s.total {
            fails.push(format!("{id}: oracle rows are inconsistent"));
        }
        let scaled: Vec<i64> = s.c.iter().map(|v| 3 * v).collect();
        check(
            "scaled count",
            count_real_roots(&scaled),
            s.total,
            &mut fails,
        );
        let two = vec![2i64; s.c.len()];
        check(
            "rational count",
            count_real_roots_rational(&s.c, &two),
            s.total,
            &mut fails,
        );
        let b = root_bound(&s.c);
        match b {
            Ok(b) => {
                let big = s.roots.iter().fold(0.0f64, |m, r| m.max(r.abs()));
                if b.is_nan() || b < big {
                    fails.push(format!("{id}: root_bound {b} below the root {big}"));
                } else {
                    #[allow(clippy::cast_possible_truncation)]
                    let e = b.ceil() as i64 + 1;
                    check(
                        "count in (-B, B]",
                        count_real_roots_in(&s.c, -e, 1, e, 1),
                        s.total,
                        &mut fails,
                    );
                }
            }
            Err(e) => fails.push(format!("{id}: root_bound {e:?}")),
        }
        let sc = sign_changes(&s.c);
        if !s.multiple && (s.pos > sc || (sc - s.pos.min(sc)) % 2 != 0) {
            fails.push(format!(
                "{id}: Descartes: {} positive roots, {sc} sign changes",
                s.pos
            ));
        }
        if has_multiple_root(&s.c) != Ok(s.multiple) {
            fails.push(format!(
                "{id}: has_multiple_root {:?}, want {}",
                has_multiple_root(&s.c),
                s.multiple
            ));
        }
        // D2.19: the square-free part has the same distinct real roots and no repeated root.
        let mut out = vec![0i128; s.c.len()];
        match square_free_part(&s.c, &mut out) {
            Ok(d) => {
                let sf: Vec<i64> = out[..=d]
                    .iter()
                    .map(|&v| i64::try_from(v).expect("square-free coefficient fits i64"))
                    .collect();
                if count_real_roots(&sf) != Ok(s.total) || has_multiple_root(&sf) != Ok(false) {
                    fails.push(format!(
                        "{id}: square_free_part {sf:?} is not square-free with the same roots"
                    ));
                }
            }
            Err(e) => fails.push(format!("{id}: square_free_part {e:?}")),
        }
        // D4.18: isolation, refinement, real_roots.
        let mut iv = vec![(0.0, 0.0); 32];
        match isolate_real_roots(&s.c, &mut iv) {
            Ok(n) if n == s.total => {
                for (k, r) in s.roots.iter().enumerate() {
                    if !(iv[k].0 <= *r && *r <= iv[k].1) {
                        fails.push(format!("{id}: interval {k} {:?} misses {r}", iv[k]));
                    }
                    if k > 0 && iv[k - 1].1 > iv[k].0 {
                        fails.push(format!("{id}: intervals {} and {k} overlap", k - 1));
                    }
                }
                let mut rr = vec![
                    RefinedRoot {
                        root: 0.0,
                        width: 0.0
                    };
                    32
                ];
                if let Ok(m) = refine_real_roots(&s.c, &iv[..n], 1e-12, &mut rr) {
                    if m != n {
                        fails.push(format!("{id}: refine gives {m} roots"));
                    }
                } else {
                    fails.push(format!("{id}: refine_real_roots failed"));
                }
            }
            other => fails.push(format!(
                "{id}: isolate_real_roots {other:?}, want {}",
                s.total
            )),
        }
        let mut rr = vec![
            RefinedRoot {
                root: 0.0,
                width: 0.0
            };
            32
        ];
        match real_roots(&s.c, &mut rr) {
            Ok(n) if n == s.total => {
                for k in 0..n {
                    let w = s.roots[k];
                    let sep = s.gap > 1e-3 || n == 1;
                    let allowed = 4.0 * f64::EPSILON * w.abs().max(f64::MIN_POSITIVE);
                    if rr[k].width < 0.0 || (k > 0 && rr[k - 1].root > rr[k].root) {
                        fails.push(format!(
                            "{id}: root {k} has width {} or is out of order",
                            rr[k].width
                        ));
                    }
                    if sep && !s.multiple && (rr[k].root - w).abs() > allowed {
                        fails.push(format!("{id}: root {k} {:e} want {w:e}", rr[k].root));
                    }
                }
            }
            other => fails.push(format!("{id}: real_roots {other:?}, want {}", s.total)),
        }
    }
    assert!(overflowed <= 6, "{overflowed} rows overflowed");
    no_fails(&fails);
}

#[test]
fn sturm_counts_in_an_interval_meet_the_fresh_points() {
    let rows = kind_rows("sturm_in");
    assert!(rows.len() >= 50);
    let mut fails = Vec::new();
    let mut overflowed = 0;
    for r in rows {
        let (id, c) = (&r[0], ints(&r[1]));
        let [an, ad, bn, bd]: [i64; 4] = [2, 3, 4, 5].map(|i| r[i].parse().unwrap_or(0));
        let want: usize = r[6].parse().unwrap_or(usize::MAX);
        let got = count_real_roots_in(&c, an, ad, bn, bd);
        if got == Err(SturmError::Overflow) && c.iter().any(|v| v.abs() > 1_000_000_000_000) {
            overflowed += 1;
            continue;
        }
        if got != Ok(want) {
            fails.push(format!("{id}: count_real_roots_in {got:?}, want {want}"));
        }
        let three = vec![3i64; c.len()];
        let g2 = count_real_roots_in_rational(&c, &three, an, ad, bn, bd);
        if g2 != Ok(want) {
            fails.push(format!("{id}: rational form {g2:?}, want {want}"));
        }
        // D4.17: additivity at the middle point (an/ad + bn/bd) / 2 = (an bd + bn ad) / (2 ad bd).
        let (mn, md) = (an * bd + bn * ad, 2 * ad * bd);
        if let (Ok(l), Ok(h)) = (
            count_real_roots_in(&c, an, ad, mn, md),
            count_real_roots_in(&c, mn, md, bn, bd),
        ) {
            if l + h != want {
                fails.push(format!("{id}: {l} + {h} != {want}"));
            }
        } else {
            fails.push(format!("{id}: the halves gave an error"));
        }
    }
    assert!(overflowed <= 20, "{overflowed} rows overflowed");
    no_fails(&fails);
}

#[test]
#[allow(clippy::too_many_lines)] // one table-driven check list; splitting hides the order
fn sturm_edges_and_hand_cases() {
    let mut fails = Vec::new();
    let bad = |e: Result<usize, SturmError>| matches!(e, Err(SturmError::InvalidInput { .. }));
    let mut chk = |name: &str, ok: bool| {
        if !ok {
            fails.push(name.to_string());
        }
    };
    chk("empty", bad(count_real_roots(&[])));
    chk("zero polynomial", bad(count_real_roots(&[0, 0, 0])));
    chk("degree 31", bad(count_real_roots(&[1; 32])));
    chk("a >= b", bad(count_real_roots_in(&[-1, 0, 1], 1, 1, 1, 1)));
    chk(
        "zero denominator",
        bad(count_real_roots_in(&[-1, 0, 1], 0, 0, 1, 1)),
    );
    chk(
        "zero rational denominator",
        bad(count_real_roots_rational(&[-1, 0, 1], &[1, 0, 1])),
    );
    chk("degree 0", count_real_roots(&[5]) == Ok(0));
    chk(
        "root at 0 is not positive",
        count_positive_roots(&[0, 1]) == Ok(0),
    );
    chk(
        "root at 0 is not negative",
        count_negative_roots(&[0, 1]) == Ok(0),
    );
    chk("root at 0 counts once", count_real_roots(&[0, 1]) == Ok(1));
    chk(
        "right end counts",
        count_real_roots_in(&[-1, 1], 0, 1, 1, 1) == Ok(1),
    );
    chk(
        "left end does not count",
        count_real_roots_in(&[-1, 1], 1, 1, 2, 1) == Ok(0),
    );
    chk(
        "sign_changes",
        sign_changes(&[1, -1, 0, 2, -3]) == 3
            && sign_changes(&[]) == 0
            && sign_changes(&[0, 0]) == 0,
    );
    let mut short = [(0.0, 0.0); 1];
    chk(
        "short intervals",
        bad(isolate_real_roots(&[-2, 0, 1], &mut short)),
    );
    // (x - 1)^2 (x + 2) = x^3 - 3x + 2.
    let mut out = [0i128; 4];
    chk(
        "square free part",
        square_free_part(&[2, -3, 0, 1], &mut out) == Ok(2) && out[..3] == [-2, 1, 1],
    );
    chk(
        "multiple root",
        has_multiple_root(&[2, -3, 0, 1]) == Ok(true)
            && has_multiple_root(&[-1, 0, 1]) == Ok(false),
    );
    let mut seq = [[0i128; 31]; 31];
    chk(
        "sturm_sequence",
        sturm_sequence(&[-2, 0, 1], &mut seq).is_ok_and(|n| n >= 2),
    );
    // coefficients of the largest size: a count or an error, never a wrong count.
    let mut big = [i64::MAX; 31];
    big[0] = i64::MIN;
    let r = count_real_roots(&big);
    chk(
        "i64 extremes give a count or Overflow",
        matches!(r, Ok(_) | Err(SturmError::Overflow)),
    );
    let all = [i64::MAX, -i64::MAX, i64::MAX, -i64::MAX, i64::MAX];
    chk(
        "degree 4 at i64::MAX",
        matches!(count_real_roots(&all), Ok(0) | Err(SturmError::Overflow)),
    );
    chk(
        "root_bound at the extremes",
        root_bound(&[i64::MIN, 1]).is_ok_and(|b| b >= 9.2e18)
            || root_bound(&[i64::MIN, 1]).is_err(),
    );
    // a tiny and a large root: (10^6 x - 1)(x - 10^6).
    let tiny_large = [1_000_000, -1_000_000_000_001, 1_000_000];
    let mut rr = [RefinedRoot {
        root: 0.0,
        width: 0.0,
    }; 4];
    let ok = real_roots(&tiny_large, &mut rr).is_ok_and(|n| {
        n == 2 && (rr[0].root - 1e-6).abs() < 1e-18 && (rr[1].root - 1e6).abs() < 1e-3
    });
    chk("tiny and large root", ok);
    let mut e = Vec::new();
    let _ = refine_real_roots(&[-2, 0, 1], &[(0.0, 1.0)], 1e-9, &mut rr).map_err(|x| e.push(x));
    no_fails(&fails);
}

// ----- Systems -----

fn make_f(family: &str, p: Vec<f64>) -> impl FnMut(&[f64], &mut [f64]) -> bool {
    let family = family.to_string();
    move |x, out| {
        match family.as_str() {
            "circle_line" => {
                out[0] = x[0] * x[0] + x[1] * x[1] - p[0];
                out[1] = x[0] - x[1] - p[1];
            }
            "exp_cubic" => {
                out[0] = libm::exp(x[0]) + x[1] - p[0];
                out[1] = x[0] + x[1] * x[1] * x[1] - p[1];
            }
            _ => {
                out[0] = x[0] + x[1] + x[2] - p[0];
                out[1] = x[0] * x[1] + x[2] - p[1];
                out[2] = x[0] - x[1] * x[2] - p[2];
            }
        }
        true
    }
}

fn make_jac(family: &str) -> impl FnMut(&[f64], &mut [f64]) -> bool {
    let family = family.to_string();
    move |x, j| {
        match family.as_str() {
            "circle_line" => j.copy_from_slice(&[2.0 * x[0], 2.0 * x[1], 1.0, -1.0]),
            "exp_cubic" => j.copy_from_slice(&[libm::exp(x[0]), 1.0, 1.0, 3.0 * x[1] * x[1]]),
            _ => j.copy_from_slice(&[1.0, 1.0, 1.0, x[1], x[0], 1.0, 1.0, -x[2], -x[1]]),
        }
        true
    }
}

#[test]
fn systems_meet_the_fresh_points() {
    let rows = kind_rows("sys");
    assert!(rows.len() >= 20);
    let mut fails = Vec::new();
    for r in rows {
        let (id, fam, p) = (&r[0], &r[1], floats(&r[2]));
        let (x0, want) = (floats(&r[3]), floats(&r[4]));
        let n = x0.len();
        let ok = |x: &[f64]| {
            x.iter()
                .zip(&want)
                .all(|(a, b)| (a - b).abs() <= 1e-6 * b.abs().max(1.0))
        };
        let mut work = vec![0.0; work_len(n)];
        let mut xa = x0.clone();
        let a = solve_system(
            make_f(fam, p.clone()),
            &mut xa,
            &SystemOptions::default(),
            &mut work,
        );
        let mut xb = x0.clone();
        let b = solve_system_with_jacobian(
            make_f(fam, p.clone()),
            make_jac(fam),
            &mut xb,
            &SystemOptions::default(),
            &mut work,
        );
        for (name, res, x) in [("difference", a, &xa), ("jacobian", b, &xb)] {
            match res {
                Ok(s) => {
                    if s.stop != SystemStop::Residual && s.stop != SystemStop::Step {
                        fails.push(format!("{id}: {name} stop {:?}", s.stop));
                    }
                    if !ok(s.x()) || s.x() != x.as_slice() || s.x().len() != n || s.f().len() != n {
                        fails.push(format!("{id}: {name} root {:?}, want {want:?}", s.x()));
                    }
                    let mut chk = vec![0.0; n];
                    make_f(fam, p.clone())(s.x(), &mut chk);
                    if chk
                        .iter()
                        .zip(s.f())
                        .any(|(u, v)| u.to_bits() != v.to_bits())
                    {
                        fails.push(format!("{id}: {name} f() is not F(x())"));
                    }
                    if s.evaluations == 0 || (name == "difference" && s.jacobian_evaluations != 0) {
                        fails.push(format!(
                            "{id}: {name} counters {} {}",
                            s.evaluations, s.jacobian_evaluations
                        ));
                    }
                }
                Err(e) => fails.push(format!("{id}: {name} {e:?}")),
            }
        }
        if xa
            .iter()
            .zip(&xb)
            .any(|(u, v)| (u - v).abs() > 1e-6 * u.abs().max(1.0))
        {
            fails.push(format!("{id}: the two routes differ"));
        }
    }
    no_fails(&fails);
}

#[test]
#[allow(clippy::too_many_lines)] // one table-driven check list; splitting hides the order
fn system_edges() {
    type Edit = fn(&mut SystemOptions<'_, f64>);
    let mut fails = Vec::new();
    let f = |x: &[f64], out: &mut [f64]| {
        out[0] = x[0] * x[0] + 1.0;
        true
    };
    let mut work = vec![0.0; work_len(1)];
    let mut x = [0.5];
    match solve_system(f, &mut x, &SystemOptions::default(), &mut work) {
        Ok(s) if s.stop == SystemStop::Residual => {
            fails.push("x^2 + 1 = 0 ended on Residual".to_string());
        }
        Ok(_) | Err(_) => {}
    }
    let mut o = SystemOptions::default();
    o.max_evals = 3;
    let mut x = [0.5];
    match solve_system(f, &mut x, &o, &mut work) {
        Ok(s) if s.evaluations > 3 => {
            fails.push(format!("evaluations {} above max_evals 3", s.evaluations));
        }
        Ok(s) if s.stop != SystemStop::EvaluationLimit => {
            fails.push(format!("max_evals 3 gives {:?}", s.stop));
        }
        _ => {}
    }
    let inv = |r: Result<_, Error<f64>>| {
        matches!(
            r.map(|_: ricemath_roots::system::SystemRoot<f64>| ()),
            Err(Error::InvalidInput { .. })
        )
    };
    let lin = |x: &[f64], out: &mut [f64]| {
        out[0] = x[0] - 1.0;
        true
    };
    let mut big = vec![0.0; work_len(51)];
    if !inv(solve_system(
        lin,
        &mut [],
        &SystemOptions::default(),
        &mut big,
    )) {
        fails.push("n = 0 is not InvalidInput".into());
    }
    if !inv(solve_system(
        lin,
        &mut vec![0.0; 51],
        &SystemOptions::default(),
        &mut big,
    )) {
        fails.push("n = 51 is not InvalidInput".into());
    }
    if !inv(solve_system(
        lin,
        &mut [0.0],
        &SystemOptions::default(),
        &mut [0.0; 3],
    )) {
        fails.push("short work is not InvalidInput".into());
    }
    if !inv(solve_system(
        lin,
        &mut [f64::NAN],
        &SystemOptions::default(),
        &mut work,
    )) {
        fails.push("NaN start is not InvalidInput".into());
    }
    let edits: [(&str, Edit); 4] = [
        ("f_tol NaN", |o| o.f_tol = f64::NAN),
        ("f_tol < 0", |o| o.f_tol = -1.0),
        ("x_tol NaN", |o| o.x_tol = f64::NAN),
        ("max_evals 0", |o| o.max_evals = 0),
    ];
    for (name, edit) in edits {
        let mut o = SystemOptions::default();
        edit(&mut o);
        if !inv(solve_system(lin, &mut [0.0], &o, &mut work)) {
            fails.push(format!("{name} is not InvalidInput"));
        }
    }
    let nan = |_: &[f64], out: &mut [f64]| {
        out[0] = f64::NAN;
        true
    };
    if !matches!(
        solve_system(nan, &mut [0.0], &SystemOptions::default(), &mut work),
        Err(Error::NonFiniteValue { .. })
    ) {
        fails.push("NaN residual at the start is not NonFiniteValue".into());
    }
    no_fails(&fails);
}
