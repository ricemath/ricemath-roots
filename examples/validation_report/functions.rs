//! Report entries of the polynomial, Sturm and system functions. Each entry replays the rows of
//! the fixture that the test of the function reads, with the tolerance of that test. The unit of
//! `max_error` is in the `unit` field; a count has the unit "roots" and the bound 0.

use core::str::FromStr;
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

// ---- fixture parsing ----

fn bad(msg: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, msg.into())
}

fn field<'a>(f: &[&'a str], i: usize) -> io::Result<&'a str> {
    f.get(i)
        .copied()
        .ok_or_else(|| bad(format!("missing field {i}")))
}

fn num<T: FromStr>(s: &str, what: &str) -> io::Result<T> {
    s.parse().map_err(|_| bad(format!("bad {what}: {s:?}")))
}

fn list<T: FromStr>(s: &str, sep: char, what: &str) -> io::Result<Vec<T>> {
    s.split(sep).map(|x| num(x, what)).collect()
}

fn pair(s: &str) -> io::Result<(f64, f64)> {
    let (re, im) = s.split_once(':').ok_or_else(|| bad("pair"))?;
    Ok((num(re, "re")?, num(im, "im")?))
}

fn at(v: &[f64], i: usize) -> f64 {
    v.get(i).copied().unwrap_or(f64::NAN)
}

// ---- polynomial ----

struct PolyRow {
    id: String,
    c: Vec<f64>,
    roots: Vec<(f64, f64)>,
    kappa: Vec<f64>,
    mult: Vec<i32>,
}

fn poly_row(l: &str) -> io::Result<PolyRow> {
    let f: Vec<&str> = l.split('\t').collect();
    let row = PolyRow {
        id: field(&f, 0)?.to_owned(),
        c: list(field(&f, 3)?, ',', "c")?,
        roots: field(&f, 4)?
            .split(';')
            .map(pair)
            .collect::<io::Result<_>>()?,
        kappa: list(field(&f, 5)?, ';', "kappa")?,
        mult: list(field(&f, 6)?, ';', "mult")?,
    };
    if row.c.len() < 2 || row.kappa.len() != row.roots.len() || row.mult.len() != row.roots.len() {
        return Err(bad(format!("{}: inconsistent lengths", row.id)));
    }
    Ok(row)
}

fn poly_rows() -> io::Result<Vec<PolyRow>> {
    let text = include_str!("../../tests/fixtures_polynomial/polynomial_roots.tsv");
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let _columns = lines.next();
    lines.map(poly_row).collect()
}

fn poly_solve(c: &[f64]) -> Option<Vec<Complex<f64>>> {
    let n = c.len().checked_sub(1)?;
    let mut roots = vec![Complex::new(0.0, 0.0); n];
    let mut work = vec![0.0; polynomial_roots_work_len(n)];
    polynomial_roots(c, &mut roots, &mut work, &Options::default()).ok()?;
    Some(roots)
}

// The tolerance of tests/polynomial.rs.
fn poly_tol(row: &PolyRow, k: usize) -> f64 {
    let n = idx(row.c.len().saturating_sub(1));
    let m = row.mult.get(k).map_or(f64::NAN, |&m| f64::from(m));
    let r = row.roots.get(k).copied().unwrap_or((f64::NAN, f64::NAN));
    16.0 * (4.0 * n * f64::EPSILON * at(&row.kappa, k)).powf(1.0 / m)
        + 4.0 * f64::EPSILON * r.0.hypot(r.1)
}

// Match each oracle root to the nearest unused computed root; return the distances.
fn poly_dist(row: &PolyRow, got: &[Complex<f64>]) -> io::Result<Vec<f64>> {
    let mut used = vec![false; got.len()];
    row.roots
        .iter()
        .map(|&(re, im)| {
            let (j, d) = got
                .iter()
                .enumerate()
                .filter(|(j, _)| used.get(*j) == Some(&false))
                .map(|(j, z)| (j, (z.re - re).hypot(z.im - im)))
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .ok_or_else(|| bad("a computed root"))?;
            if let Some(u) = used.get_mut(j) {
                *u = true;
            }
            Ok(d)
        })
        .collect()
}

fn complex_pairs(re: &[f64], im: &[f64]) -> Vec<Complex<f64>> {
    re.iter()
        .zip(im)
        .map(|(&a, &b)| Complex::new(a, b))
        .collect()
}

// The closed-form roots of a quadratic or a cubic row.
enum Closed {
    Other,
    Failed,
    Found(Vec<Complex<f64>>),
}

fn closed_form(c: &[f64]) -> Closed {
    let roots = match *c {
        [c0, c1, c2] => quadratic_roots(c2, c1, c0)
            .ok()
            .map(|q| complex_pairs(&q.re, &q.im)),
        [c0, c1, c2, c3] => cubic_roots(c3, c2, c1, c0)
            .ok()
            .map(|q| complex_pairs(&q.re, &q.im)),
        _ => return Closed::Other,
    };
    roots.map_or(Closed::Failed, Closed::Found)
}

struct PolyTallies {
    all: Tally,
    errors: Tally,
    quad: Tally,
    cubic: Tally,
}

fn poly_error_bounds(t: &mut PolyTallies, row: &PolyRow, got: &[Complex<f64>]) {
    let mut e = vec![0.0; got.len()];
    if polynomial_root_errors(&row.c, got, &mut e).is_err() {
        t.errors.error_rows += 1;
        return;
    }
    t.errors.rows += 1;
    let slack = (0..row.roots.len())
        .map(|k| poly_tol(row, k))
        .fold(0.0, f64::max);
    for (z, bound) in got.iter().zip(&e) {
        let nearest = row
            .roots
            .iter()
            .map(|&(re, im)| (z.re - re).hypot(z.im - im))
            .fold(f64::INFINITY, f64::min);
        t.errors
            .max
            .record(&row.id, (nearest - bound).max(0.0), slack);
    }
}

fn poly_row_entry(t: &mut PolyTallies, row: &PolyRow) -> io::Result<()> {
    let Some(got) = poly_solve(&row.c) else {
        t.all.error_rows += 1;
        return Ok(());
    };
    t.all.rows += 1;
    for (k, d) in poly_dist(row, &got)?.iter().enumerate() {
        t.all.max.record(&row.id, *d, poly_tol(row, k));
    }
    if row.id.starts_with("random.") {
        poly_error_bounds(t, row, &got);
    }
    let closed = closed_form(&row.c);
    if matches!(closed, Closed::Other) {
        return Ok(());
    }
    let tally = if row.c.len() == 3 {
        &mut t.quad
    } else {
        &mut t.cubic
    };
    let Closed::Found(g) = closed else {
        tally.error_rows += 1;
        return Ok(());
    };
    tally.rows += 1;
    for (k, d) in poly_dist(row, &g)?.iter().enumerate() {
        tally.max.record(&row.id, *d, poly_tol(row, k));
    }
    Ok(())
}

fn polynomial_entries(out: &mut impl Write) -> io::Result<()> {
    let unit = "distance to the oracle root, unit of x";
    let mut t = PolyTallies {
        all: Tally::default(),
        errors: Tally::default(),
        quad: Tally::default(),
        cubic: Tally::default(),
    };
    for row in &poly_rows()? {
        poly_row_entry(&mut t, row)?;
    }
    finish(out, "quadratic_roots", unit, &t.quad)?;
    finish(out, "cubic_roots", unit, &t.cubic)?;
    finish(out, "polynomial_roots", unit, &t.all)?;
    finish(
        out,
        "polynomial_root_errors",
        "distance beyond the error bound, unit of x",
        &t.errors,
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

fn interval(s: &str) -> io::Result<([i64; 4], usize)> {
    let (ends, n) = s.split_once(':').ok_or_else(|| bad("interval"))?;
    let (a, b) = ends.split_once(',').ok_or_else(|| bad("ends"))?;
    let (an, ad) = a.split_once('/').ok_or_else(|| bad("a"))?;
    let (bn, bd) = b.split_once('/').ok_or_else(|| bad("b"))?;
    Ok((
        [
            num(an, "integer")?,
            num(ad, "integer")?,
            num(bn, "integer")?,
            num(bd, "integer")?,
        ],
        num(n, "count")?,
    ))
}

fn sturm_row(l: &str) -> io::Result<SturmRow> {
    let f: Vec<&str> = l.split('\t').collect();
    let roots_text = field(&f, 4)?;
    Ok(SturmRow {
        id: field(&f, 0)?.to_owned(),
        c: list(field(&f, 2)?, ',', "integer")?,
        count: num(field(&f, 3)?, "count")?,
        roots: if roots_text.is_empty() {
            Vec::new()
        } else {
            roots_text
                .split(';')
                .filter(|x| !x.is_empty())
                .map(|x| num(x, "root"))
                .collect::<io::Result<_>>()?
        },
        ivs: field(&f, 5)?
            .split(';')
            .map(interval)
            .collect::<io::Result<_>>()?,
        well: field(&f, 6)? == "1",
    })
}

fn sturm_rows() -> io::Result<Vec<SturmRow>> {
    let text = include_str!("../../tests/fixtures_sturm/sturm.tsv");
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let _columns = lines.next();
    lines.map(sturm_row).collect()
}

// A count is exact or the error `Overflow`; return `None` for Overflow.
fn exact<T>(row: &SturmRow, r: Result<T, SturmError>) -> io::Result<Option<T>> {
    match r {
        Ok(v) => Ok(Some(v)),
        Err(SturmError::Overflow) => Ok(None),
        Err(e) => Err(bad(format!("{}: {e}", row.id))),
    }
}

fn diff(a: usize, b: usize) -> f64 {
    idx(a.abs_diff(b))
}

#[derive(Default)]
struct SturmTallies {
    count: Tally,
    count_rational: Tally,
    count_in: Tally,
    count_in_rational: Tally,
    pos: Tally,
    neg: Tally,
    bound: Tally,
    iso: Tally,
    refine: Tally,
    real: Tally,
}

// Record a count against the wanted count; an overflow is an error row.
fn tally_count(
    t: &mut Tally,
    r: &SturmRow,
    res: Result<usize, SturmError>,
    want: usize,
) -> io::Result<()> {
    match exact(r, res)? {
        Some(n) => {
            t.rows += 1;
            t.max.record(&r.id, diff(n, want), 0.0);
        }
        None => t.error_rows += 1,
    }
    Ok(())
}

fn sturm_counts(t: &mut SturmTallies, r: &SturmRow) -> io::Result<()> {
    let ones = vec![1_i64; r.c.len()];
    tally_count(&mut t.count, r, count_real_roots(&r.c), r.count)?;
    tally_count(
        &mut t.count_rational,
        r,
        count_real_roots_rational(&r.c, &ones),
        r.count,
    )?;
    for (iv, want) in &r.ivs {
        let [a, b, c, d] = *iv;
        tally_count(
            &mut t.count_in,
            r,
            count_real_roots_in(&r.c, a, b, c, d),
            *want,
        )?;
        let rational = count_real_roots_in_rational(&r.c, &ones, a, b, c, d);
        tally_count(&mut t.count_in_rational, r, rational, *want)?;
    }
    // The oracle roots are the distinct real roots; a root at 0 is neither sign.
    let want_pos = r.roots.iter().filter(|x| **x > 0.0).count();
    let want_neg = r.roots.iter().filter(|x| **x < 0.0).count();
    tally_count(&mut t.pos, r, count_positive_roots(&r.c), want_pos)?;
    tally_count(&mut t.neg, r, count_negative_roots(&r.c), want_neg)?;
    // Every oracle root lies inside the bound: the error is the excess of |x| over it.
    match exact(r, root_bound(&r.c))? {
        Some(b) => {
            t.bound.rows += 1;
            let top = r.roots.iter().fold(0.0_f64, |m, x| m.max(x.abs()));
            t.bound.max.record(&r.id, (top - b).max(0.0), 0.0);
        }
        None => t.bound.error_rows += 1,
    }
    Ok(())
}

// The mismatch of the isolating intervals: the count and the roots in each interval.
fn isolation_mismatch(r: &SturmRow, found: &[(f64, f64)]) -> f64 {
    let mut bad = diff(found.len(), r.count);
    for &(lo, hi) in found {
        let inside = r
            .roots
            .iter()
            .filter(|&&x| {
                (lo < x && x <= hi) || (lo.total_cmp(&hi).is_eq() && x.total_cmp(&lo).is_eq())
            })
            .count();
        bad += diff(inside, 1);
    }
    bad
}

fn sturm_refine(t: &mut SturmTallies, r: &SturmRow, found: &[(f64, f64)]) -> io::Result<()> {
    // The tolerance of refine_real_roots in tests/sturm.rs is 1e-3 in the unit of x.
    let mut done = [RefinedRoot {
        root: 0.0,
        width: 0.0,
    }; 30];
    let tol = 1e-3;
    if found.len() == r.roots.len()
        && exact(r, refine_real_roots(&r.c, found, tol, &mut done))?.is_some()
    {
        t.refine.rows += 1;
        for (d, x) in done.iter().zip(&r.roots) {
            t.refine.max.record(
                &r.id,
                (d.root - x).abs(),
                tol + 4.0 * f64::EPSILON * x.abs(),
            );
        }
    } else {
        t.refine.skipped += 1;
    }
    Ok(())
}

fn sturm_real(t: &mut SturmTallies, r: &SturmRow) -> io::Result<()> {
    let mut out_roots = [RefinedRoot {
        root: 0.0,
        width: 0.0,
    }; 30];
    if exact(r, real_roots(&r.c, &mut out_roots))?.is_none() {
        t.real.error_rows += 1;
        return Ok(());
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
        t.real.skipped += 1;
        return Ok(());
    }
    t.real.rows += 1;
    for (got, x) in out_roots.iter().zip(&r.roots) {
        let ulp = f64::EPSILON * x.abs().max(f64::MIN_POSITIVE);
        t.real
            .max
            .record(&r.id, (got.root - x).abs(), 4.0 * ulp.max(1e-300));
    }
    Ok(())
}

fn sturm_row_entry(t: &mut SturmTallies, r: &SturmRow) -> io::Result<()> {
    sturm_counts(t, r)?;
    let mut iv = [(0.0, 0.0); 30];
    let Some(n) = exact(r, isolate_real_roots(&r.c, &mut iv))? else {
        t.iso.error_rows += 1;
        t.refine.error_rows += 1;
        t.real.error_rows += 1;
        return Ok(());
    };
    let found = iv.get(..n).ok_or_else(|| bad("interval count"))?;
    t.iso.rows += 1;
    t.iso.max.record(&r.id, isolation_mismatch(r, found), 0.0);
    sturm_refine(t, r, found)?;
    sturm_real(t, r)
}

fn sturm_entries(out: &mut impl Write) -> io::Result<()> {
    let unit = "roots";
    let mut t = SturmTallies::default();
    for r in &sturm_rows()? {
        sturm_row_entry(&mut t, r)?;
    }
    finish(out, "count_real_roots", unit, &t.count)?;
    finish(out, "count_real_roots_rational", unit, &t.count_rational)?;
    finish(out, "count_real_roots_in", unit, &t.count_in)?;
    finish(
        out,
        "count_real_roots_in_rational",
        unit,
        &t.count_in_rational,
    )?;
    finish(out, "count_positive_roots", unit, &t.pos)?;
    finish(out, "count_negative_roots", unit, &t.neg)?;
    finish(
        out,
        "root_bound",
        "excess of the largest root over the bound, unit of x",
        &t.bound,
    )?;
    finish(
        out,
        "isolate_real_roots",
        "roots (count and interval mismatches)",
        &t.iso,
    )?;
    finish(
        out,
        "refine_real_roots",
        "distance to the oracle root, unit of x",
        &t.refine,
    )?;
    finish(
        out,
        "real_roots",
        "distance to the oracle root, unit of x",
        &t.real,
    )
}

// ---- system ----

const DATA: &str = include_str!("../../tests/systems_data/systems.tsv");

fn floats(s: &str) -> io::Result<Vec<f64>> {
    s.split(';')
        .filter(|t| !t.is_empty() && *t != "none")
        .map(|t| num(t, "float"))
        .collect()
}

fn case(name: &str) -> io::Result<(Vec<f64>, Vec<f64>, Vec<f64>)> {
    let line = DATA
        .lines()
        .find(|l| l.split('\t').next() == Some(name))
        .ok_or_else(|| bad(format!("case {name} not in the data file")))?;
    let c: Vec<&str> = line.split('\t').collect();
    Ok((
        floats(field(&c, 2)?)?,
        floats(field(&c, 3)?)?,
        floats(field(&c, 4)?)?,
    ))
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
    u32::try_from(i).map_or(f64::NAN, f64::from)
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

type SysFn = fn(&[f64], &mut [f64]) -> bool;
type Case = (Vec<f64>, Vec<f64>, Vec<f64>);

// Solve a case with the analytic Jacobian; the tolerance is 1e-9.
fn jac_case(id: &str, f: (SysFn, SysFn), c: &Case, t: &mut Tally) {
    let mut x = c.0.clone();
    let work = &mut vec![0.0; work_len(x.len())];
    let ok = solve_system_with_jacobian(f.0, f.1, &mut x, &SystemOptions::default(), work).is_ok();
    record(t, id, ok, max_err(&x, &c.2), 1e-9);
}

fn system_entries(out: &mut impl Write) -> io::Result<()> {
    let unit = "largest absolute error of an unknown, unit of x";
    let mut fd = Tally::default();
    let mut jac = Tally::default();
    // The tolerances are those of tests/system.rs.
    let lin = case("linear4")?;
    let linear = |x: &[f64], o: &mut [f64]| {
        for i in 0..4 {
            let s: f64 = (0..4).map(|j| v(&lin.1, i * 4 + j) * v(x, j)).sum();
            set(o, i, s - v(&lin.1, 16 + i));
        }
        true
    };
    let ros = case("rosenbrock")?;
    let pow = case("powell_singular")?;
    let bvp = case("boundary10")?;
    let cir = case("circle_hyperbola")?;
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
            a.get(..16).is_some_and(|s| {
                o.copy_from_slice(s);
                true
            })
        },
        &mut x,
        &opts,
        &mut vec![0.0; work_len(4)],
    )
    .is_ok();
    record(&mut jac, "linear4", ok, max_err(&x, &lin.2), 1e-13);
    jac_case("rosenbrock", (rosenbrock, rosenbrock_jac), &ros, &mut jac);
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
    jac_case("circle_hyperbola", (circle, circle_jac), &cir, &mut jac);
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
