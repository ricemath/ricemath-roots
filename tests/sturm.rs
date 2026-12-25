//! Real root count and isolation: the module `sturm` against the exact fixture
//! `tests/fixtures_sturm/sturm.tsv` (made by `tools/oracle/gen_sturm.py`) and hand cases.

use ricemath_roots::sturm::{
    RefinedRoot, SturmError, count_negative_roots, count_positive_roots, count_real_roots,
    count_real_roots_in, count_real_roots_in_rational, count_real_roots_rational,
    has_multiple_root, isolate_real_roots, real_roots, refine_real_roots, root_bound, sign_changes,
    square_free_part, sturm_sequence,
};

struct Row {
    id: String,
    c: Vec<i64>,
    count: usize,
    roots: Vec<f64>,
    ivs: Vec<([i64; 4], usize)>,
    well: bool,
}

fn rows() -> Vec<Row> {
    let text = include_str!("fixtures_sturm/sturm.tsv");
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let _columns = lines.next();
    lines
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            let ivs = f[5]
                .split(';')
                .map(|s| {
                    let (ends, n) = s.split_once(':').unwrap();
                    let (a, b) = ends.split_once(',').unwrap();
                    let (an, ad) = a.split_once('/').unwrap();
                    let (bn, bd) = b.split_once('/').unwrap();
                    let p = |x: &str| x.parse::<i64>().unwrap();
                    ([p(an), p(ad), p(bn), p(bd)], n.parse::<usize>().unwrap())
                })
                .collect();
            Row {
                id: f[0].to_string(),
                c: f[2].split(',').map(|x| x.parse().unwrap()).collect(),
                count: f[3].parse().unwrap(),
                roots: f[4]
                    .split(';')
                    .filter(|x| !x.is_empty())
                    .map(|x| x.parse().unwrap())
                    .collect(),
                ivs,
                well: f[6] == "1",
            }
        })
        .collect()
}

#[test]
fn hand_cases() {
    assert_eq!(count_real_roots(&[-2, 0, 1]), Ok(2));
    assert_eq!(count_real_roots_in(&[-2, 0, 1], 0, 1, 2, 1), Ok(1));
    assert_eq!(count_real_roots(&[1, -3, 0, 1]), Ok(3));
    assert_eq!(count_real_roots_in(&[1, -3, 0, 1], 0, 1, 2, 1), Ok(2));
    assert_eq!(count_real_roots(&[1, 0, 0, 0, 1]), Ok(0));
    assert_eq!(has_multiple_root(&[2, -3, 0, 1]), Ok(true));
    assert_eq!(has_multiple_root(&[1, -3, 0, 1]), Ok(false));
    let mut out = [0i128; 4];
    assert_eq!(square_free_part(&[2, -3, 0, 1], &mut out), Ok(2));
    assert_eq!(&out[..3], &[-2, 1, 1]);
    assert_eq!(count_real_roots(&[2, -3, 0, 1]), Ok(2));
    assert_eq!(count_real_roots_in(&[2, -3, 0, 1], 0, 1, 2, 1), Ok(1));
    assert_eq!(root_bound(&[1, -3, 0, 1]), Ok(4.0));
    assert_eq!(count_positive_roots(&[1, -3, 0, 1]), Ok(2));
    assert_eq!(count_negative_roots(&[1, -3, 0, 1]), Ok(1));
    // x (x - 1) (x + 1): a root at 0 is neither positive nor negative.
    assert_eq!(count_positive_roots(&[0, -1, 0, 1]), Ok(1));
    assert_eq!(count_negative_roots(&[0, -1, 0, 1]), Ok(1));
    assert_eq!(count_real_roots(&[0, -1, 0, 1]), Ok(3));
    assert_eq!(count_real_roots(&[5]), Ok(0));
    assert_eq!(count_real_roots(&[0, 3]), Ok(1));
}

#[test]
fn values_at_infinity_and_points() {
    // V at -inf, 0, 2, +inf = 2, 1, 0, 0 for x^2 - 2: counts in (-inf..]
    assert_eq!(count_real_roots_in(&[-2, 0, 1], -100, 1, 0, 1), Ok(1));
    assert_eq!(count_real_roots_in(&[-2, 0, 1], 2, 1, 100, 1), Ok(0));
    // Sequence of x^3 - 3x + 1: P, 3x^2 - 3 (primitive x^2 - 1), 2x - 1, then a positive constant.
    let mut seq = [[0i128; 31]; 31];
    let n = sturm_sequence(&[1, -3, 0, 1], &mut seq).unwrap();
    assert_eq!(n, 4);
    assert_eq!(&seq[1][..3], &[-1, 0, 1]);
    assert_eq!(&seq[2][..2], &[-1, 2]);
    assert!(seq[3][0] > 0);
}

#[test]
fn rational_forms() {
    // x^2 - 1/4
    assert_eq!(count_real_roots_rational(&[-1, 0, 1], &[4, 1, 1]), Ok(2));
    assert_eq!(
        count_real_roots_in_rational(&[-1, 0, 1], &[4, 1, 1], 0, 1, 1, 1),
        Ok(1)
    );
    assert_eq!(
        count_real_roots_in_rational(&[-1, 0, 1], &[4, 1, 1], 1, 2, 1, 1),
        Ok(0)
    );
}

#[test]
fn descartes_and_bound() {
    assert_eq!(sign_changes(&[1, -3, 0, 1]), 2);
    assert_eq!(sign_changes(&[]), 0);
    for r in rows() {
        let b = root_bound(&r.c).unwrap();
        assert!(r.roots.iter().all(|x| x.abs() < b), "{}", r.id);
        let Ok(pos) = count_positive_roots(&r.c) else {
            continue;
        };
        // The sign changes bound the positive roots counted with multiplicity: distinct count
        // is at most the bound.
        assert!(pos <= sign_changes(&r.c), "{}", r.id);
    }
}

#[test]
fn fixture_counts_exact() {
    let rows = rows();
    assert_eq!(rows.len(), 100);
    // A count is exact or the error Overflow, never another number.
    let mut exact = 0;
    for r in &rows {
        match count_real_roots(&r.c) {
            Ok(n) => {
                assert_eq!(n, r.count, "{}", r.id);
                exact += 1;
            }
            Err(e) => assert_eq!(e, SturmError::Overflow, "{}", r.id),
        }
        for (iv, want) in &r.ivs {
            match count_real_roots_in(&r.c, iv[0], iv[1], iv[2], iv[3]) {
                Ok(n) => assert_eq!(n, *want, "{} {:?}", r.id, iv),
                Err(e) => assert_eq!(e, SturmError::Overflow, "{}", r.id),
            }
        }
    }
    assert!(exact >= 90, "only {exact} exact counts");
}

#[test]
fn fixture_isolation_and_refinement() {
    let mut done = 0;
    for r in rows() {
        let mut iv = [(0.0, 0.0); 30];
        let n = match isolate_real_roots(&r.c, &mut iv) {
            Ok(n) => n,
            Err(SturmError::Overflow) => continue,
            Err(e) => panic!("{}: {e}", r.id),
        };
        done += 1;
        assert_eq!(n, r.count, "{}", r.id);
        for (k, &(lo, hi)) in iv[..n].iter().enumerate() {
            let inside: Vec<_> = r
                .roots
                .iter()
                .filter(|&&x| {
                    (lo < x && x <= hi) || (lo.total_cmp(&hi).is_eq() && x.total_cmp(&lo).is_eq())
                })
                .collect();
            assert_eq!(inside.len(), 1, "{} interval {k}", r.id);
            if k > 0 {
                assert!(iv[k - 1].1 <= lo, "{} order", r.id);
            }
        }
        let mut out = [RefinedRoot {
            root: 0.0,
            width: 0.0,
        }; 30];
        let m = real_roots(&r.c, &mut out).unwrap();
        assert_eq!(m, n);
        for (k, x) in r.roots.iter().enumerate() {
            let sep = r
                .roots
                .iter()
                .filter(|&&y| y.total_cmp(x).is_ne())
                .map(|y| (y - x).abs())
                .fold(f64::MAX, f64::min);
            if !r.well || sep < 1.0 {
                continue; // the 4 ulp rule is for well-separated roots only
            }
            let err = (out[k].root - x).abs();
            let ulp = f64::EPSILON * x.abs().max(f64::MIN_POSITIVE);
            assert!(
                err <= 4.0 * ulp.max(1e-300),
                "{} root {k}: {} vs {x}",
                r.id,
                out[k].root
            );
        }
    }
    assert!(done >= 50, "only {done} rows isolated");
}

#[test]
fn refine_tolerance_and_width() {
    let c = [-2i64, 0, 1];
    let mut iv = [(0.0, 0.0); 2];
    isolate_real_roots(&c, &mut iv).unwrap();
    let mut out = [RefinedRoot {
        root: 0.0,
        width: 0.0,
    }; 2];
    refine_real_roots(&c, &iv, 1e-3, &mut out).unwrap();
    assert!((out[1].root - 2f64.sqrt()).abs() <= 1e-3);
    assert!(out[1].width <= 1e-3 + 4.0 * f64::EPSILON);
}

#[test]
fn point_interval_for_dyadic_root() {
    // (x - 1)(x - 3)(2x - 1) = 2x^3 - 9x^2 + 10x - 3.
    let mut iv = [(0.0, 0.0); 3];
    let c2 = [-3i64, 10, -9, 2];
    assert_eq!(isolate_real_roots(&c2, &mut iv), Ok(3));
    let mut out = [RefinedRoot {
        root: 0.0,
        width: 0.0,
    }; 3];
    real_roots(&c2, &mut out).unwrap();
    assert_eq!([out[0].root, out[1].root, out[2].root], [0.5, 1.0, 3.0]);
}

#[test]
fn product_one_to_ten() {
    // prod (x - i), i = 1..10: coefficients up to 12_753_576.
    let mut c = vec![1i64];
    for i in 1..=10i64 {
        let mut n = vec![0i64; c.len() + 1];
        for (k, &v) in c.iter().enumerate() {
            n[k + 1] += v;
            n[k] -= i * v;
        }
        c = n;
    }
    assert_eq!(c.iter().map(|x| x.abs()).max(), Some(12_753_576));
    // The count is 10 or the error Overflow, never another number.
    match count_real_roots(&c) {
        Ok(n) => assert_eq!(n, 10),
        Err(e) => assert_eq!(e, SturmError::Overflow),
    }
    match count_real_roots_in(&c, 0, 1, 11, 1) {
        Ok(n) => assert_eq!(n, 10),
        Err(e) => assert_eq!(e, SturmError::Overflow),
    }
}

#[test]
fn invalid_inputs() {
    let bad = |r: Result<usize, SturmError>| matches!(r, Err(SturmError::InvalidInput { .. }));
    assert!(bad(count_real_roots(&[])));
    assert!(bad(count_real_roots(&[0, 0, 0])));
    assert!(bad(count_real_roots(&[1; 32])));
    assert!(
        count_real_roots(&[1; 31]).is_ok()
            || count_real_roots(&[1; 31]) == Err(SturmError::Overflow)
    );
    assert!(bad(count_real_roots_in(&[-2, 0, 1], 1, 1, 1, 1)));
    assert!(bad(count_real_roots_in(&[-2, 0, 1], 2, 1, 1, 1)));
    assert!(bad(count_real_roots_in(&[-2, 0, 1], 0, 0, 1, 1)));
    assert!(bad(count_real_roots_in(&[-2, 0, 1], 0, 1, 1, 0)));
    assert!(bad(count_real_roots_rational(&[1, 1], &[1, 0])));
    assert!(bad(count_real_roots_rational(&[1, 1], &[1])));
    let mut tiny = [(0.0, 0.0); 1];
    assert!(bad(isolate_real_roots(&[-2, 0, 1], &mut tiny)));
    let mut out = [RefinedRoot {
        root: 0.0,
        width: 0.0,
    }; 2];
    assert!(bad(refine_real_roots(
        &[-2, 0, 1],
        &[(0.0, 2.0)],
        -1.0,
        &mut out
    )));
    assert!(bad(refine_real_roots(
        &[-2, 0, 1],
        &[(2.0, 3.0)],
        0.0,
        &mut out
    )));
    assert!(root_bound(&[]).is_err());
}

#[test]
fn overflow_is_an_error() {
    // Huge coefficients at degree 30 overflow i128 in the remainders.
    let mut c = [i64::MAX / 3; 31];
    for (i, x) in c.iter_mut().enumerate() {
        if i % 3 == 0 {
            *x = -*x / (i64::try_from(i).unwrap() + 1);
        }
    }
    match count_real_roots(&c) {
        Ok(_) => {}
        Err(e) => assert_eq!(e, SturmError::Overflow),
    }
    // A point with a large numerator at degree 30 must overflow, not wrap.
    let mut p = [0i64; 31];
    p[30] = 1;
    p[0] = -1;
    assert_eq!(
        count_real_roots_in(&p, 0, 1, i64::MAX, 1),
        Err(SturmError::Overflow)
    );
}
