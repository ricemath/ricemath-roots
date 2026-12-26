//! The polynomial exports of the C library against the mpmath fixture (read in place), with the
//! tolerance of `tests/polynomial.rs`.
use core::error::Error;
use ricemath_roots_capi::*;

type Fallible<T = ()> = Result<T, Box<dyn Error>>;

struct Row {
    id: String,
    c: Vec<f64>,
    roots: Vec<(f64, f64)>,
    kappa: Vec<f64>,
    mult: Vec<i32>,
}

fn rows() -> Fallible<Vec<Row>> {
    let text = include_str!("../../tests/fixtures_polynomial/polynomial_roots.tsv");
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let _columns = lines.next();
    lines
        .map(|l| -> Fallible<Row> {
            let f: Vec<&str> = l.split('\t').collect();
            let pair = |s: &str| -> Fallible<(f64, f64)> {
                let (re, im) = s.split_once(':').ok_or("root without a colon")?;
                Ok((re.parse::<f64>()?, im.parse::<f64>()?))
            };
            let col = |i: usize| f.get(i).copied().ok_or("missing column");
            Ok(Row {
                id: col(0)?.to_string(),
                c: col(3)?
                    .split(',')
                    .map(str::parse)
                    .collect::<Result<_, _>>()?,
                roots: col(4)?.split(';').map(pair).collect::<Fallible<_>>()?,
                kappa: col(5)?
                    .split(';')
                    .map(str::parse)
                    .collect::<Result<_, _>>()?,
                mult: col(6)?
                    .split(';')
                    .map(str::parse)
                    .collect::<Result<_, _>>()?,
            })
        })
        .collect()
}

fn tolerance(row: &Row, k: usize) -> Fallible<f64> {
    let n = f64::from(u32::try_from(row.c.len() - 1)?);
    let m = f64::from(*row.mult.get(k).ok_or("no multiplicity")?);
    let &(root_re, root_im) = row.roots.get(k).ok_or("no root")?;
    let kappa = *row.kappa.get(k).ok_or("no condition number")?;
    let size = root_re.hypot(root_im);
    Ok(16.0 * (4.0 * n * f64::EPSILON * kappa).powf(1.0 / m) + 4.0 * f64::EPSILON * size)
}

fn check(row: &Row, re: &[f64], im: &[f64]) -> Fallible {
    let mut used = vec![false; re.len()];
    for (k, &(rr, ri)) in row.roots.iter().enumerate() {
        let (j, d) = re
            .iter()
            .zip(im)
            .enumerate()
            .filter(|(j, _)| used.get(*j) == Some(&false))
            .map(|(j, (&x, &y))| (j, (x - rr).hypot(y - ri)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .ok_or("no root left")?;
        *used.get_mut(j).ok_or("bad index")? = true;
        assert!(d <= tolerance(row, k)?, "{} root {k}: {d:e}", row.id);
    }
    Ok(())
}

// Given each fixture row, when the C export runs, then each root is within the Rust tolerance.
#[test]
fn polynomial_export_matches_the_fixture() -> Fallible {
    for row in rows()? {
        let n = row.c.len() - 1;
        let (mut re, mut im) = (vec![0.0; n], vec![0.0; n]);
        let mut work = vec![0.0; rm_roots_polynomial_work_len(n)];
        let mut sweeps = 0_u32;
        let mut e = core::mem::MaybeUninit::<RmRootsError<f64>>::uninit();
        // SAFETY: every pointer is valid for the stated count; detail may be null.
        let s = unsafe {
            rm_roots_polynomial(
                row.c.as_ptr(),
                row.c.len(),
                re.as_mut_ptr(),
                im.as_mut_ptr(),
                work.as_mut_ptr(),
                work.len(),
                100,
                core::ptr::addr_of_mut!(sweeps),
                e.as_mut_ptr(),
            )
        };
        assert_eq!(s, 0, "{}", row.id);
        check(&row, &re, &im)?;
        let mut err = vec![0.0; n];
        // SAFETY: every pointer is valid for the stated count; detail may be null.
        let s = unsafe {
            rm_roots_polynomial_errors(
                row.c.as_ptr(),
                row.c.len(),
                re.as_ptr(),
                im.as_ptr(),
                err.as_mut_ptr(),
                core::ptr::null_mut(),
            )
        };
        assert_eq!(s, 0);
        assert!(err.iter().all(|x| x.is_finite() && *x >= 0.0));
        if n == 2 || n == 3 {
            let c = &row.c;
            let (mut qr, mut qi) = ([0.0; 3], [0.0; 3]);
            let s = if n == 2 {
                // SAFETY: re and im have room for 2 values; detail may be null.
                unsafe {
                    rm_roots_quadratic(
                        c[2],
                        c[1],
                        c[0],
                        qr.as_mut_ptr(),
                        qi.as_mut_ptr(),
                        core::ptr::null_mut(),
                    )
                }
            } else {
                // SAFETY: re and im have room for 3 values; detail may be null.
                unsafe {
                    rm_roots_cubic(
                        c[3],
                        c[2],
                        c[1],
                        c[0],
                        qr.as_mut_ptr(),
                        qi.as_mut_ptr(),
                        core::ptr::null_mut(),
                    )
                }
            };
            assert_eq!(s, 0);
            check(&row, qr.get(..n).ok_or("n")?, qi.get(..n).ok_or("n")?)?;
        }
    }
    Ok(())
}

// Given invalid input, when the exports run, then they return status 3 or 5 and fill the detail.
#[test]
fn invalid_input_gives_a_status_and_a_reason() {
    let mut re = [0.0_f64; 3];
    let mut im = [0.0_f64; 3];
    let mut d = core::mem::MaybeUninit::<RmRootsError<f64>>::uninit();
    // SAFETY: every pointer is valid for the stated count; detail may be null.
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
    // SAFETY: status 3 means the export wrote the detail.
    let d = unsafe { d.assume_init() };
    assert_eq!(d.status, 3);
    assert_ne!(d.reason[0], 0);
    let c = [1.0_f64, f64::NAN, 1.0];
    let mut work = [0.0; 9];
    // SAFETY: every pointer is valid for the stated count; detail may be null.
    let s = unsafe {
        rm_roots_polynomial(
            c.as_ptr(),
            3,
            re.as_mut_ptr(),
            im.as_mut_ptr(),
            work.as_mut_ptr(),
            9,
            100,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        )
    };
    assert_eq!(s, 3);
    // SAFETY: every pointer is valid for the stated count; detail may be null.
    let s = unsafe {
        rm_roots_polynomial(
            core::ptr::null(),
            3,
            re.as_mut_ptr(),
            im.as_mut_ptr(),
            work.as_mut_ptr(),
            9,
            100,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        )
    };
    assert_eq!(s, 5);
}
