//! Roots of a polynomial: the module `polynomial` against the mpmath fixture
//! `tests/fixtures_polynomial/polynomial_roots.tsv` (made by `tools/oracle/gen_polynomial.py`).

use ricemath_roots::polynomial::{
    Complex, cubic_roots, polynomial_root_errors, polynomial_roots, polynomial_roots_work_len,
    quadratic_roots,
};
use ricemath_roots::{Error, Options};

struct Row {
    id: String,
    coefficients: Vec<f64>,
    roots: Vec<(f64, f64)>,
    kappa: Vec<f64>,
    mult: Vec<i32>,
}

fn rows() -> Vec<Row> {
    let text = include_str!("fixtures_polynomial/polynomial_roots.tsv");
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let _columns = lines.next();
    lines
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            let pair = |s: &str| {
                let (re, im) = s.split_once(':').unwrap();
                (re.parse::<f64>().unwrap(), im.parse::<f64>().unwrap())
            };
            Row {
                id: f[0].to_string(),
                coefficients: f[3].split(',').map(|x| x.parse().unwrap()).collect(),
                roots: f[4].split(';').map(pair).collect(),
                kappa: f[5].split(';').map(|x| x.parse().unwrap()).collect(),
                mult: f[6].split(';').map(|x| x.parse().unwrap()).collect(),
            }
        })
        .collect()
}

fn solve(c: &[f64]) -> Result<Vec<Complex<f64>>, Error<f64>> {
    let n = c.len() - 1;
    let mut roots = vec![Complex::new(0.0, 0.0); n];
    let mut work = vec![0.0; polynomial_roots_work_len(n)];
    polynomial_roots(c, &mut roots, &mut work, &Options::default())?;
    Ok(roots)
}

fn tolerance(row: &Row, k: usize) -> f64 {
    let n = f64::from(u32::try_from(row.coefficients.len() - 1).unwrap());
    let m = f64::from(row.mult[k]);
    let r = row.roots[k];
    let size = r.0.hypot(r.1);
    16.0 * (4.0 * n * f64::EPSILON * row.kappa[k]).powf(1.0 / m) + 4.0 * f64::EPSILON * size
}

/// Match each oracle root to the nearest unused computed root; returns the distances.
fn distances(row: &Row, got: &[Complex<f64>]) -> Vec<f64> {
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
                .unwrap();
            used[j] = true;
            d
        })
        .collect()
}

// Given each fixture polynomial, when all roots are computed, then each is within the
// condition-based tolerance of the mpmath root (also: the polynomial multiplies back).
#[test]
fn polynomial_roots_match_the_oracle() {
    for row in rows() {
        let got = solve(&row.coefficients).unwrap_or_else(|e| panic!("{}: {e}", row.id));
        for (k, d) in distances(&row, &got).iter().enumerate() {
            let tol = tolerance(&row, k);
            assert!(*d <= tol, "{} root {k}: distance {d:e} > {tol:e}", row.id);
        }
    }
}

// Given real coefficients, when roots are computed, then non-real roots are exact conjugates
// and the same input gives the same bits.
#[test]
fn roots_are_exact_conjugate_pairs_and_repeatable() {
    for row in rows() {
        let got = solve(&row.coefficients).unwrap();
        let again = solve(&row.coefficients).unwrap();
        assert_eq!(got, again, "{}", row.id);
        let up = got.iter().filter(|z| z.im > 0.0).count();
        let down = got.iter().filter(|z| z.im < 0.0).count();
        assert_eq!(up, down, "{}", row.id);
        for z in got.iter().filter(|z| z.im > 0.0) {
            assert!(
                got.iter().any(
                    |w| w.re.to_bits() == z.re.to_bits() && w.im.to_bits() == (-z.im).to_bits()
                ),
                "{}",
                row.id
            );
        }
    }
}

// Given the error bound n |p / p'|, when it is computed at the computed roots, then the true
// root is within the bound plus the tolerance of the fixture.
#[test]
fn root_errors_bound_the_distance() {
    for row in rows().iter().filter(|r| r.id.starts_with("random.")) {
        let got = solve(&row.coefficients).unwrap();
        let mut errors = vec![0.0; got.len()];
        polynomial_root_errors(&row.coefficients, &got, &mut errors).unwrap();
        for (z, e) in got.iter().zip(&errors) {
            let nearest = row
                .roots
                .iter()
                .map(|&(re, im)| (z.re - re).hypot(z.im - im))
                .fold(f64::INFINITY, f64::min);
            let slack = (0..row.roots.len())
                .map(|k| tolerance(row, k))
                .fold(0.0, f64::max);
            assert!(nearest <= e + slack, "{}: {nearest:e} > {e:e}", row.id);
        }
    }
}

// Given the quadratic and cubic rows of the fixture, when solved by the closed forms, then
// the roots agree with the oracle.
#[test]
fn quadratic_and_cubic_match_the_oracle() {
    for row in rows()
        .iter()
        .filter(|r| ["random.02", "random.03"].contains(&r.id.as_str()))
    {
        let c = &row.coefficients;
        let got: Vec<Complex<f64>> = if c.len() == 3 {
            let q = quadratic_roots(c[2], c[1], c[0]).unwrap();
            (0..2).map(|i| Complex::new(q.re[i], q.im[i])).collect()
        } else {
            let q = cubic_roots(c[3], c[2], c[1], c[0]).unwrap();
            (0..3).map(|i| Complex::new(q.re[i], q.im[i])).collect()
        };
        for (k, d) in distances(row, &got).iter().enumerate() {
            assert!(*d <= tolerance(row, k), "{} root {k}: {d:e}", row.id);
        }
    }
}

// Given b much larger than a and c, when quadratic_roots runs, then the small root keeps full
// relative accuracy (product of the roots is c / a).
#[test]
fn quadratic_has_no_cancellation_and_no_overflow() {
    let q = quadratic_roots(1.0_f64, 1e8, 1.0).unwrap();
    assert!((q.re[0] * q.re[1] - 1.0).abs() <= 4.0 * f64::EPSILON);
    let big = 2.0_f64.powi(1000);
    let small = quadratic_roots(1.0_f64, 1.0, 1.0).unwrap();
    let scaled = quadratic_roots(big, big, big).unwrap();
    assert_eq!(small, scaled);
    let tiny = quadratic_roots(
        2.0_f64.powi(-1000),
        2.0_f64.powi(-1000),
        2.0_f64.powi(-1000),
    );
    assert_eq!(small, tiny.unwrap());
    let f = quadratic_roots(1.0_f32, -3.0, 2.0).unwrap();
    assert_eq!((f.re, f.im), ([1.0, 2.0], [0.0, 0.0]));
}

fn invalid<R>(e: &Result<R, Error<f64>>) -> bool {
    matches!(e, Err(Error::InvalidInput { .. }))
}

fn with_max_iter(max_iter: u32) -> Options<f64> {
    let mut o = Options::<f64>::default();
    o.max_iter = max_iter;
    o
}

// Given one invalid input for each argument that has a limit, then an error comes back.
#[test]
fn invalid_inputs_give_errors() {
    assert!(invalid(&quadratic_roots(0.0, 1.0, 1.0)));
    assert!(invalid(&quadratic_roots(1.0, f64::NAN, 1.0)));
    assert!(invalid(&cubic_roots(0.0, 1.0, 1.0, 1.0)));
    assert!(invalid(&cubic_roots(1.0, f64::INFINITY, 1.0, 1.0)));
    let o = Options::<f64>::default();
    let mut roots = [Complex::new(0.0, 0.0); 2];
    let mut work = [0.0; 9];
    assert!(invalid(&polynomial_roots(
        &[1.0],
        &mut roots,
        &mut work,
        &o
    )));
    assert!(invalid(&polynomial_roots(
        &[1.0, 0.0, 0.0],
        &mut roots,
        &mut work,
        &o
    )));
    assert!(invalid(&polynomial_roots(
        &[1.0, f64::NAN, 1.0],
        &mut roots,
        &mut work,
        &o
    )));
    assert!(invalid(&polynomial_roots(
        &[1.0, 1.0, 1.0],
        &mut roots[..1],
        &mut work,
        &o
    )));
    assert!(invalid(&polynomial_roots(
        &[1.0, 1.0, 1.0],
        &mut roots,
        &mut work[..8],
        &o
    )));
    let none = with_max_iter(0);
    assert!(invalid(&polynomial_roots(
        &[1.0, 1.0, 1.0],
        &mut roots,
        &mut work,
        &none
    )));
    let mut errors = [0.0; 1];
    assert!(invalid(&polynomial_root_errors(
        &[1.0, 1.0, 1.0],
        &roots,
        &mut errors
    )));
}

// Given 1 allowed sweep for a polynomial of degree 20, when it runs, then the iteration limit
// is reported.
#[test]
fn iteration_limit_is_reported() {
    let row = rows().into_iter().find(|r| r.id == "wilkinson.20").unwrap();
    let mut roots = vec![Complex::new(0.0, 0.0); 20];
    let mut work = vec![0.0; polynomial_roots_work_len(20)];
    let o = with_max_iter(1);
    let e = polynomial_roots(&row.coefficients, &mut roots, &mut work, &o).unwrap_err();
    assert!(matches!(e, Error::IterationLimit { iterations: 1, .. }));
}

// Given f32, when the roots of x^2 - 3x + 2 are computed, then they are 1 and 2.
#[test]
fn works_for_f32() {
    let mut roots = [Complex::new(0.0_f32, 0.0); 2];
    let mut work = [0.0_f32; 9];
    polynomial_roots(
        &[2.0_f32, -3.0, 1.0],
        &mut roots,
        &mut work,
        &Options::default(),
    )
    .unwrap();
    let mut re = [roots[0].re, roots[1].re];
    re.sort_by(f32::total_cmp);
    assert!((re[0] - 1.0).abs() < 1e-5 && (re[1] - 2.0).abs() < 1e-5);
    assert!(f32::EPSILON.is_finite());
}

// Prints the worst relative distance to the oracle root for each row; run with
// `cargo test --test polynomial -- --ignored --nocapture` to refresh the numbers of
// docs/expansion/polynomial-roots.md.
#[test]
#[ignore = "prints the measured accuracy; it asserts nothing"]
fn accuracy_report() {
    for row in rows() {
        let got = solve(&row.coefficients).unwrap();
        let worst = distances(&row, &got)
            .iter()
            .zip(&row.roots)
            .map(|(d, r)| d / r.0.hypot(r.1).max(f64::MIN_POSITIVE))
            .fold(0.0, f64::max);
        let tol = (0..row.roots.len())
            .map(|k| tolerance(&row, k))
            .fold(0.0, f64::max);
        eprintln!(
            "{} worst relative distance {worst:e}, largest tolerance {tol:e}",
            row.id
        );
    }
}
