//! The polynomial exports of the C library against the mpmath fixture (read in place), with the
//! tolerance of `tests/polynomial.rs`.
use ricemath_roots_capi::*;

struct Row {
    id: String,
    c: Vec<f64>,
    roots: Vec<(f64, f64)>,
    kappa: Vec<f64>,
    mult: Vec<i32>,
}

fn rows() -> Vec<Row> {
    let text = include_str!("../../tests/fixtures_polynomial/polynomial_roots.tsv");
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
                c: f[3].split(',').map(|x| x.parse().unwrap()).collect(),
                roots: f[4].split(';').map(pair).collect(),
                kappa: f[5].split(';').map(|x| x.parse().unwrap()).collect(),
                mult: f[6].split(';').map(|x| x.parse().unwrap()).collect(),
            }
        })
        .collect()
}

fn tolerance(row: &Row, k: usize) -> f64 {
    let n = (row.c.len() - 1) as f64;
    let m = f64::from(row.mult[k]);
    let size = row.roots[k].0.hypot(row.roots[k].1);
    16.0 * (4.0 * n * f64::EPSILON * row.kappa[k]).powf(1.0 / m) + 4.0 * f64::EPSILON * size
}

fn check(row: &Row, re: &[f64], im: &[f64]) {
    let mut used = vec![false; re.len()];
    for (k, &(rr, ri)) in row.roots.iter().enumerate() {
        let (j, d) = (0..re.len())
            .filter(|j| !used[*j])
            .map(|j| (j, (re[j] - rr).hypot(im[j] - ri)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap();
        used[j] = true;
        assert!(d <= tolerance(row, k), "{} root {k}: {d:e}", row.id);
    }
}

// Given each fixture row, when the C export runs, then each root is within the Rust tolerance.
#[test]
fn polynomial_export_matches_the_fixture() {
    for row in rows() {
        let n = row.c.len() - 1;
        let (mut re, mut im) = (vec![0.0; n], vec![0.0; n]);
        let mut work = vec![0.0; rm_roots_polynomial_work_len(n)];
        let mut sweeps = 0_u32;
        let mut e = std::mem::MaybeUninit::<RmRootsError<f64>>::uninit();
        let s = unsafe {
            rm_roots_polynomial(
                row.c.as_ptr(),
                row.c.len(),
                re.as_mut_ptr(),
                im.as_mut_ptr(),
                work.as_mut_ptr(),
                work.len(),
                100,
                &mut sweeps,
                e.as_mut_ptr(),
            )
        };
        assert_eq!(s, 0, "{}", row.id);
        check(&row, &re, &im);
        let mut err = vec![0.0; n];
        let s = unsafe {
            rm_roots_polynomial_errors(
                row.c.as_ptr(),
                row.c.len(),
                re.as_ptr(),
                im.as_ptr(),
                err.as_mut_ptr(),
                std::ptr::null_mut(),
            )
        };
        assert_eq!(s, 0);
        assert!(err.iter().all(|x| x.is_finite() && *x >= 0.0));
        if n == 2 || n == 3 {
            let c = &row.c;
            let (mut qr, mut qi) = ([0.0; 3], [0.0; 3]);
            let s = unsafe {
                if n == 2 {
                    rm_roots_quadratic(
                        c[2],
                        c[1],
                        c[0],
                        qr.as_mut_ptr(),
                        qi.as_mut_ptr(),
                        std::ptr::null_mut(),
                    )
                } else {
                    rm_roots_cubic(
                        c[3],
                        c[2],
                        c[1],
                        c[0],
                        qr.as_mut_ptr(),
                        qi.as_mut_ptr(),
                        std::ptr::null_mut(),
                    )
                }
            };
            assert_eq!(s, 0);
            check(&row, &qr[..n], &qi[..n]);
        }
    }
}

// Given invalid input, when the exports run, then they return status 3 or 5 and fill the detail.
#[test]
fn invalid_input_gives_a_status_and_a_reason() {
    let mut re = [0.0_f64; 3];
    let mut im = [0.0_f64; 3];
    let mut d = std::mem::MaybeUninit::<RmRootsError<f64>>::uninit();
    let s = unsafe {
        rm_roots_quadratic(
            0.0,
            1.0,
            1.0,
            re.as_mut_ptr(),
            im.as_mut_ptr(),
            d.as_mut_ptr(),
        )
    };
    assert_eq!(s, 3);
    let d = unsafe { d.assume_init() };
    assert_eq!(d.status, 3);
    assert_ne!(d.reason[0], 0);
    let c = [1.0_f64, f64::NAN, 1.0];
    let mut work = [0.0; 9];
    let s = unsafe {
        rm_roots_polynomial(
            c.as_ptr(),
            3,
            re.as_mut_ptr(),
            im.as_mut_ptr(),
            work.as_mut_ptr(),
            9,
            100,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    assert_eq!(s, 3);
    let s = unsafe {
        rm_roots_polynomial(
            std::ptr::null(),
            3,
            re.as_mut_ptr(),
            im.as_mut_ptr(),
            work.as_mut_ptr(),
            9,
            100,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    assert_eq!(s, 5);
}
