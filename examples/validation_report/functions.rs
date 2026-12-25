//! Report entries of the polynomial, Sturm and system functions. Each entry replays the rows of
//! the fixture that the test of the function reads, with the tolerance of that test. The unit of
//! `max_error` is in the `unit` field; a count has the unit "roots" and the bound 0.

#![expect(
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::too_many_lines,
    clippy::similar_names,
    reason = "a report generator over fixed fixtures: a malformed row must stop the run"
)]

use std::io::{self, Write};

use super::Maximum;
use ricemath_roots::Options;
use ricemath_roots::polynomial::{
    Complex, cubic_roots, polynomial_root_errors, polynomial_roots, polynomial_roots_work_len,
    quadratic_roots,
};
use ricemath_roots::sturm::{
    RefinedRoot, SturmError, count_negative_roots, count_positive_roots, count_real_roots,
    count_real_roots_in, count_real_roots_in_rational, count_real_roots_rational,
    isolate_real_roots, real_roots, refine_real_roots, root_bound,
};
use ricemath_roots::system::{SystemOptions, solve_system, solve_system_with_jacobian, work_len};

#[derive(Default)]
struct Tally {
    rows: usize,
    skipped: usize,
    error_rows: usize,
    max: Maximum,
}

fn finish(out: &mut impl Write, name: &str, unit: &str, t: &Tally) -> io::Result<()> {
    write!(
        out,
        "{{\"solver\":{name:?},\"type\":\"f64\",\"rows\":{},\"skipped\":{},\"error_rows\":{},\"unit\":{unit:?},\"max_error\":",
        t.rows, t.skipped, t.error_rows
    )?;
    t.max.write(out)?;
    writeln!(out, "}},")
}

// ---- polynomial ----

struct PolyRow {
    id: String,
    c: Vec<f64>,
    roots: Vec<(f64, f64)>,
    kappa: Vec<f64>,
    mult: Vec<i32>,
}

fn poly_rows() -> Vec<PolyRow> {
    let text = include_str!("../../tests/fixtures_polynomial/polynomial_roots.tsv");
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let _columns = lines.next();
    lines
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            let pair = |s: &str| {
                let (re, im) = s.split_once(':').expect("pair");
                (
                    re.parse::<f64>().expect("re"),
                    im.parse::<f64>().expect("im"),
                )
            };
            PolyRow {
                id: f[0].to_owned(),
                c: f[3].split(',').map(|x| x.parse().expect("c")).collect(),
                roots: f[4].split(';').map(pair).collect(),
                kappa: f[5].split(';').map(|x| x.parse().expect("kappa")).collect(),
                mult: f[6].split(';').map(|x| x.parse().expect("mult")).collect(),
            }
        })
        .collect()
}

fn poly_solve(c: &[f64]) -> Option<Vec<Complex<f64>>> {
    let n = c.len() - 1;
    let mut roots = vec![Complex::new(0.0, 0.0); n];
    let mut work = vec![0.0; polynomial_roots_work_len(n)];
    polynomial_roots(c, &mut roots, &mut work, &Options::default()).ok()?;
    Some(roots)
}

// The tolerance of tests/polynomial.rs.
fn poly_tol(row: &PolyRow, k: usize) -> f64 {
    let n = f64::from(u32::try_from(row.c.len() - 1).expect("degree"));
    let m = f64::from(row.mult[k]);
    let r = row.roots[k];
    16.0 * (4.0 * n * f64::EPSILON * row.kappa[k]).powf(1.0 / m)
        + 4.0 * f64::EPSILON * r.0.hypot(r.1)
}

// Match each oracle root to the nearest unused computed root; return the distances.
fn poly_dist(row: &PolyRow, got: &[Complex<f64>]) -> Vec<f64> {
    let mut used = vec![false; got.len()];
    row.roots
        .iter()
        .map(|&(re, im)| {
            let (j, d) = got
                .iter()
                .enumerate()
                .filter(|(j, _)| !used[*j])
                .map(|(j, z)| (j, (z.re - re).hypot(z.im - im)))
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .expect("a computed root");
            used[j] = true;
            d
        })
        .collect()
}

fn polynomial_entries(out: &mut impl Write) -> io::Result<()> {
    let rows = poly_rows();
    let unit = "distance to the oracle root, unit of x";
    let mut all = Tally::default();
    let mut errors = Tally::default();
    let mut quad = Tally::default();
    let mut cubic = Tally::default();
    for row in &rows {
        let Some(got) = poly_solve(&row.c) else {
            all.error_rows += 1;
            continue;
        };
        all.rows += 1;
        for (k, d) in poly_dist(row, &got).iter().enumerate() {
            all.max.record(&row.id, *d, poly_tol(row, k));
        }
        if row.id.starts_with("random.") {
            let mut e = vec![0.0; got.len()];
            if polynomial_root_errors(&row.c, &got, &mut e).is_err() {
                errors.error_rows += 1;
                continue;
            }
            errors.rows += 1;
            let slack = (0..row.roots.len())
                .map(|k| poly_tol(row, k))
                .fold(0.0, f64::max);
            for (z, bound) in got.iter().zip(&e) {
                let nearest = row
                    .roots
                    .iter()
                    .map(|&(re, im)| (z.re - re).hypot(z.im - im))
                    .fold(f64::INFINITY, f64::min);
                errors
                    .max
                    .record(&row.id, (nearest - bound).max(0.0), slack);
            }
        }
        let c = &row.c;
        let closed: Option<(Vec<Complex<f64>>, bool)> = match c.len() {
            3 => quadratic_roots(c[2], c[1], c[0]).ok().map(|q| {
                (
                    (0..2).map(|i| Complex::new(q.re[i], q.im[i])).collect(),
                    true,
                )
            }),
            4 => cubic_roots(c[3], c[2], c[1], c[0]).ok().map(|q| {
                (
                    (0..3).map(|i| Complex::new(q.re[i], q.im[i])).collect(),
                    false,
                )
            }),
            _ => continue,
        };
        let (tally, is_quad) = if c.len() == 3 {
            (&mut quad, true)
        } else {
            (&mut cubic, false)
        };
        let Some((g, _)) = closed else {
            tally.error_rows += 1;
            continue;
        };
        debug_assert_eq!(is_quad, c.len() == 3);
        tally.rows += 1;
        for (k, d) in poly_dist(row, &g).iter().enumerate() {
            tally.max.record(&row.id, *d, poly_tol(row, k));
        }
    }
    finish(out, "quadratic_roots", unit, &quad)?;
    finish(out, "cubic_roots", unit, &cubic)?;
    finish(out, "polynomial_roots", unit, &all)?;
    finish(
        out,
        "polynomial_root_errors",
        "distance beyond the error bound, unit of x",
        &errors,
    )
}

// ---- sturm ----

struct SturmRow {
    id: String,
    c: Vec<i64>,
    count: usize,
    roots: Vec<f64>,
    ivs: Vec<([i64; 4], usize)>,
    well: bool,
}

fn sturm_rows() -> Vec<SturmRow> {
    let text = include_str!("../../tests/fixtures_sturm/sturm.tsv");
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let _columns = lines.next();
    lines
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            let p = |x: &str| x.parse::<i64>().expect("integer");
            let ivs = f[5]
                .split(';')
                .map(|s| {
                    let (ends, n) = s.split_once(':').expect("interval");
                    let (a, b) = ends.split_once(',').expect("ends");
                    let (an, ad) = a.split_once('/').expect("a");
                    let (bn, bd) = b.split_once('/').expect("b");
                    (
                        [p(an), p(ad), p(bn), p(bd)],
                        n.parse::<usize>().expect("count"),
                    )
                })
                .collect();
            SturmRow {
                id: f[0].to_owned(),
                c: f[2].split(',').map(p).collect(),
                count: f[3].parse().expect("count"),
                roots: f[4]
                    .split(';')
                    .filter(|x| !x.is_empty())
                    .map(|x| x.parse().expect("root"))
                    .collect(),
                ivs,
                well: f[6] == "1",
            }
        })
        .collect()
}

// A count is exact or the error `Overflow`; return `None` for Overflow.
fn exact<T>(row: &SturmRow, r: Result<T, SturmError>) -> Option<T> {
    match r {
        Ok(v) => Some(v),
        Err(SturmError::Overflow) => None,
        Err(e) => panic!("{}: {e}", row.id),
    }
}

fn diff(a: usize, b: usize) -> f64 {
    f64::from(u32::try_from(a.abs_diff(b)).expect("small count"))
}

fn sturm_entries(out: &mut impl Write) -> io::Result<()> {
    let rows = sturm_rows();
    let unit = "roots";
    let (mut cr, mut crr, mut cri, mut crir) = (
        Tally::default(),
        Tally::default(),
        Tally::default(),
        Tally::default(),
    );
    let (mut pos, mut neg, mut bound) = (Tally::default(), Tally::default(), Tally::default());
    let (mut iso, mut refine, mut real) = (Tally::default(), Tally::default(), Tally::default());
    for r in &rows {
        let ones = vec![1_i64; r.c.len()];
        match exact(r, count_real_roots(&r.c)) {
            Some(n) => {
                cr.rows += 1;
                cr.max.record(&r.id, diff(n, r.count), 0.0);
            }
            None => cr.error_rows += 1,
        }
        match exact(r, count_real_roots_rational(&r.c, &ones)) {
            Some(n) => {
                crr.rows += 1;
                crr.max.record(&r.id, diff(n, r.count), 0.0);
            }
            None => crr.error_rows += 1,
        }
        for (iv, want) in &r.ivs {
            match exact(r, count_real_roots_in(&r.c, iv[0], iv[1], iv[2], iv[3])) {
                Some(n) => {
                    cri.rows += 1;
                    cri.max.record(&r.id, diff(n, *want), 0.0);
                }
                None => cri.error_rows += 1,
            }
            let rational = count_real_roots_in_rational(&r.c, &ones, iv[0], iv[1], iv[2], iv[3]);
            match exact(r, rational) {
                Some(n) => {
                    crir.rows += 1;
                    crir.max.record(&r.id, diff(n, *want), 0.0);
                }
                None => crir.error_rows += 1,
            }
        }
        // The oracle roots are the distinct real roots; a root at 0 is neither sign.
        let want_pos = r.roots.iter().filter(|x| **x > 0.0).count();
        let want_neg = r.roots.iter().filter(|x| **x < 0.0).count();
        match exact(r, count_positive_roots(&r.c)) {
            Some(n) => {
                pos.rows += 1;
                pos.max.record(&r.id, diff(n, want_pos), 0.0);
            }
            None => pos.error_rows += 1,
        }
        match exact(r, count_negative_roots(&r.c)) {
            Some(n) => {
                neg.rows += 1;
                neg.max.record(&r.id, diff(n, want_neg), 0.0);
            }
            None => neg.error_rows += 1,
        }
        // Every oracle root lies inside the bound: the error is the excess of |x| over it.
        match exact(r, root_bound(&r.c)) {
            Some(b) => {
                bound.rows += 1;
                let top = r.roots.iter().fold(0.0_f64, |m, x| m.max(x.abs()));
                bound.max.record(&r.id, (top - b).max(0.0), 0.0);
            }
            None => bound.error_rows += 1,
        }
        let mut iv = [(0.0, 0.0); 30];
        let Some(n) = exact(r, isolate_real_roots(&r.c, &mut iv)) else {
            iso.error_rows += 1;
            refine.error_rows += 1;
            real.error_rows += 1;
            continue;
        };
        iso.rows += 1;
        let mut bad = diff(n, r.count);
        for &(lo, hi) in &iv[..n] {
            let inside = r
                .roots
                .iter()
                .filter(|&&x| {
                    (lo < x && x <= hi) || (lo.total_cmp(&hi).is_eq() && x.total_cmp(&lo).is_eq())
                })
                .count();
            bad += diff(inside, 1);
        }
        iso.max.record(&r.id, bad, 0.0);
        // The tolerance of refine_real_roots in tests/sturm.rs is 1e-3 in the unit of x.
        let mut done = [RefinedRoot {
            root: 0.0,
            width: 0.0,
        }; 30];
        let tol = 1e-3;
        if n == r.roots.len()
            && exact(r, refine_real_roots(&r.c, &iv[..n], tol, &mut done)).is_some()
        {
            refine.rows += 1;
            for (k, x) in r.roots.iter().enumerate() {
                refine.max.record(
                    &r.id,
                    (done[k].root - x).abs(),
                    tol + 4.0 * f64::EPSILON * x.abs(),
                );
            }
        } else {
            refine.skipped += 1;
        }
        let mut out_roots = [RefinedRoot {
            root: 0.0,
            width: 0.0,
        }; 30];
        if exact(r, real_roots(&r.c, &mut out_roots)).is_none() {
            real.error_rows += 1;
            continue;
        }
        // The 4 ulp rule of tests/sturm.rs is for well-separated roots only.
        let spread = |x: &f64| {
            r.roots
                .iter()
                .filter(|&&y| y.total_cmp(x).is_ne())
                .map(|y| (y - x).abs())
                .fold(f64::MAX, f64::min)
        };
        if !r.well || r.roots.iter().any(|x| spread(x) < 1.0) {
            real.skipped += 1;
            continue;
        }
        real.rows += 1;
        for (k, x) in r.roots.iter().enumerate() {
            let ulp = f64::EPSILON * x.abs().max(f64::MIN_POSITIVE);
            real.max
                .record(&r.id, (out_roots[k].root - x).abs(), 4.0 * ulp.max(1e-300));
        }
    }
    finish(out, "count_real_roots", unit, &cr)?;
    finish(out, "count_real_roots_rational", unit, &crr)?;
    finish(out, "count_real_roots_in", unit, &cri)?;
    finish(out, "count_real_roots_in_rational", unit, &crir)?;
    finish(out, "count_positive_roots", unit, &pos)?;
    finish(out, "count_negative_roots", unit, &neg)?;
    finish(
        out,
        "root_bound",
        "excess of the largest root over the bound, unit of x",
        &bound,
    )?;
    finish(
        out,
        "isolate_real_roots",
        "roots (count and interval mismatches)",
        &iso,
    )?;
    finish(
        out,
        "refine_real_roots",
        "distance to the oracle root, unit of x",
        &refine,
    )?;
    finish(
        out,
        "real_roots",
        "distance to the oracle root, unit of x",
        &real,
    )
}

// ---- system ----

const DATA: &str = include_str!("../../tests/systems_data/systems.tsv");

fn floats(s: &str) -> Vec<f64> {
    s.split(';')
        .filter(|t| !t.is_empty() && *t != "none")
        .map(|t| t.parse().expect("float"))
        .collect()
}

fn case(name: &str) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let line = DATA
        .lines()
        .find(|l| l.split('\t').next() == Some(name))
        .expect("case in the data file");
    let c: Vec<&str> = line.split('\t').collect();
    (floats(c[2]), floats(c[3]), floats(c[4]))
}

fn v(s: &[f64], i: usize) -> f64 {
    s.get(i).copied().unwrap_or(f64::NAN)
}

fn set(s: &mut [f64], i: usize, val: f64) {
    if let Some(e) = s.get_mut(i) {
        *e = val;
    }
}

fn max_err(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).fold(0.0, |m, (p, q)| m.max((p - q).abs()))
}

fn rosenbrock(x: &[f64], out: &mut [f64]) -> bool {
    set(out, 0, 10.0 * (v(x, 1) - v(x, 0) * v(x, 0)));
    set(out, 1, 1.0 - v(x, 0));
    true
}

fn rosenbrock_jac(x: &[f64], out: &mut [f64]) -> bool {
    out.copy_from_slice(&[-20.0 * v(x, 0), 10.0, -1.0, 0.0]);
    true
}

fn powell(x: &[f64], out: &mut [f64]) -> bool {
    set(out, 0, v(x, 0) + 10.0 * v(x, 1));
    set(out, 1, 5.0_f64.sqrt() * (v(x, 2) - v(x, 3)));
    set(out, 2, (v(x, 1) - 2.0 * v(x, 2)).powi(2));
    set(out, 3, 10.0_f64.sqrt() * (v(x, 0) - v(x, 3)).powi(2));
    true
}

const N_BVP: usize = 10;

fn idx(i: usize) -> f64 {
    f64::from(u32::try_from(i).expect("small index"))
}

fn boundary(x: &[f64], out: &mut [f64]) -> bool {
    let h = 1.0 / (idx(N_BVP) + 1.0);
    for i in 0..N_BVP {
        let left = if i == 0 { 0.0 } else { v(x, i - 1) };
        let right = if i + 1 == N_BVP { 0.0 } else { v(x, i + 1) };
        let t = (idx(i) + 1.0) * h;
        let w = v(x, i) + t + 1.0;
        set(
            out,
            i,
            2.0 * v(x, i) - left - right + h * h * w * w * w / 2.0,
        );
    }
    true
}

fn boundary_jac(x: &[f64], out: &mut [f64]) -> bool {
    let h = 1.0 / (idx(N_BVP) + 1.0);
    out.fill(0.0);
    for i in 0..N_BVP {
        let t = (idx(i) + 1.0) * h;
        let w = v(x, i) + t + 1.0;
        set(out, i * N_BVP + i, 2.0 + 1.5 * h * h * w * w);
        if i > 0 {
            set(out, i * N_BVP + i - 1, -1.0);
        }
        if i + 1 < N_BVP {
            set(out, i * N_BVP + i + 1, -1.0);
        }
    }
    true
}

fn circle(x: &[f64], out: &mut [f64]) -> bool {
    set(out, 0, v(x, 0) * v(x, 0) + v(x, 1) * v(x, 1) - 4.0);
    set(out, 1, v(x, 0) * v(x, 1) - 1.0);
    true
}

fn circle_jac(x: &[f64], out: &mut [f64]) -> bool {
    out.copy_from_slice(&[2.0 * v(x, 0), 2.0 * v(x, 1), v(x, 1), v(x, 0)]);
    true
}

fn system_entries(out: &mut impl Write) -> io::Result<()> {
    let unit = "largest absolute error of an unknown, unit of x";
    let mut fd = Tally::default();
    let mut jac = Tally::default();
    // The tolerances are those of tests/system.rs.
    let lin = case("linear4");
    let linear = |x: &[f64], o: &mut [f64]| {
        for i in 0..4 {
            let s: f64 = (0..4).map(|j| v(&lin.1, i * 4 + j) * v(x, j)).sum();
            set(o, i, s - v(&lin.1, 16 + i));
        }
        true
    };
    let ros = case("rosenbrock");
    let pow = case("powell_singular");
    let bvp = case("boundary10");
    let cir = case("circle_hyperbola");
    let opts = SystemOptions::default();
    let mut x = lin.0.clone();
    let ok = solve_system(linear, &mut x, &opts, &mut vec![0.0; work_len(4)]).is_ok();
    record(&mut fd, "linear4", ok, max_err(&x, &lin.2), 1e-9);
    let mut x = ros.0.clone();
    let ok = solve_system(rosenbrock, &mut x, &opts, &mut vec![0.0; work_len(2)]).is_ok();
    record(&mut fd, "rosenbrock", ok, max_err(&x, &ros.2), 1e-9);
    let mut x = pow.0.clone();
    let mut slow = SystemOptions::default();
    slow.f_tol = 1e-8;
    let ok = solve_system(powell, &mut x, &slow, &mut vec![0.0; work_len(4)]).is_ok();
    record(&mut fd, "powell_singular", ok, max_err(&x, &pow.2), 1e-2);
    let mut x = bvp.0.clone();
    let ok = solve_system(boundary, &mut x, &opts, &mut vec![0.0; work_len(10)]).is_ok();
    record(&mut fd, "boundary10", ok, max_err(&x, &bvp.2), 1e-9);
    let mut x = cir.0.clone();
    let ok = solve_system(circle, &mut x, &opts, &mut vec![0.0; work_len(2)]).is_ok();
    record(&mut fd, "circle_hyperbola", ok, max_err(&x, &cir.2), 1e-9);

    let a = lin.1.clone();
    let mut x = lin.0.clone();
    let ok = solve_system_with_jacobian(
        linear,
        |_, o| {
            o.copy_from_slice(&a[..16]);
            true
        },
        &mut x,
        &opts,
        &mut vec![0.0; work_len(4)],
    )
    .is_ok();
    record(&mut jac, "linear4", ok, max_err(&x, &lin.2), 1e-13);
    let mut x = ros.0.clone();
    let ok = solve_system_with_jacobian(
        rosenbrock,
        rosenbrock_jac,
        &mut x,
        &opts,
        &mut vec![0.0; work_len(2)],
    )
    .is_ok();
    record(&mut jac, "rosenbrock", ok, max_err(&x, &ros.2), 1e-9);
    let mut x = bvp.0.clone();
    let ok = solve_system_with_jacobian(
        boundary,
        boundary_jac,
        &mut x,
        &opts,
        &mut vec![0.0; work_len(10)],
    )
    .is_ok();
    record(&mut jac, "boundary10", ok, max_err(&x, &bvp.2), 1e-9);
    let mut x = cir.0.clone();
    let ok = solve_system_with_jacobian(
        circle,
        circle_jac,
        &mut x,
        &opts,
        &mut vec![0.0; work_len(2)],
    )
    .is_ok();
    record(&mut jac, "circle_hyperbola", ok, max_err(&x, &cir.2), 1e-9);
    finish(out, "solve_system", unit, &fd)?;
    finish(out, "solve_system_with_jacobian", unit, &jac)
}

fn record(t: &mut Tally, id: &str, ok: bool, error: f64, tolerance: f64) {
    if ok {
        t.rows += 1;
        t.max.record(id, error, tolerance);
    } else {
        t.error_rows += 1;
    }
}

/// Write the entries of the functions, each line ending with a comma (the old entries follow).
pub(crate) fn entries(out: &mut impl Write) -> io::Result<()> {
    polynomial_entries(out)?;
    sturm_entries(out)?;
    system_entries(out)
}
