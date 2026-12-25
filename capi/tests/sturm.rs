//! C boundary tests for the real root count exports, against `tests/fixtures_sturm/sturm.tsv`
//! (read in place) with the tolerance of `tests/sturm.rs`.
use ricemath_roots_capi::*;
use std::ptr::{null, null_mut};

const TSV: &str = include_str!("../../tests/fixtures_sturm/sturm.tsv");

struct Row {
    id: String,
    c: Vec<i64>,
    count: u32,
    roots: Vec<f64>,
    ivs: Vec<([i64; 4], u32)>,
}

fn rows() -> Vec<Row> {
    TSV.lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            let ivs = f[5]
                .split(';')
                .map(|s| {
                    let (e, n) = s.split_once(':').unwrap();
                    let (a, b) = e.split_once(',').unwrap();
                    let (an, ad) = a.split_once('/').unwrap();
                    let (bn, bd) = b.split_once('/').unwrap();
                    let p = |x: &str| x.parse::<i64>().unwrap();
                    ([p(an), p(ad), p(bn), p(bd)], n.parse().unwrap())
                })
                .collect();
            Row {
                id: f[0].into(),
                c: f[2].split(',').map(|x| x.parse().unwrap()).collect(),
                count: f[3].parse().unwrap(),
                roots: f[4]
                    .split(';')
                    .filter(|x| !x.is_empty())
                    .map(|x| x.parse().unwrap())
                    .collect(),
                ivs,
            }
        })
        .collect()
}

#[test]
fn fixture_counts_and_roots() {
    let mut exact = 0;
    for r in rows() {
        let mut out = 0u32;
        // SAFETY: valid buffers for every pointer.
        let s = unsafe { rm_roots_count_real_roots(r.c.as_ptr(), r.c.len(), &mut out, null_mut()) };
        assert!(s == RM_ROOTS_OK || s == RM_ROOTS_OVERFLOW, "{}", r.id);
        if s == RM_ROOTS_OK {
            assert_eq!(out, r.count, "{}", r.id);
            exact += 1;
        }
        for (iv, want) in &r.ivs {
            // SAFETY: valid buffers.
            let s = unsafe {
                rm_roots_count_real_roots_in(
                    r.c.as_ptr(),
                    r.c.len(),
                    iv[0],
                    iv[1],
                    iv[2],
                    iv[3],
                    &mut out,
                    null_mut(),
                )
            };
            assert!(s == RM_ROOTS_OK || s == RM_ROOTS_OVERFLOW, "{}", r.id);
            if s == RM_ROOTS_OK {
                assert_eq!(out, *want, "{}", r.id);
            }
        }
        let mut buf = [RmRootsRefined::default(); 31];
        let mut k = 0usize;
        // SAFETY: valid buffers.
        let s = unsafe {
            rm_roots_real_roots(
                r.c.as_ptr(),
                r.c.len(),
                buf.as_mut_ptr(),
                31,
                &mut k,
                null_mut(),
            )
        };
        if s == RM_ROOTS_OK {
            assert_eq!(k, r.roots.len(), "{}", r.id);
            for (got, want) in buf[..k].iter().zip(&r.roots) {
                assert!(
                    (got.root - want).abs() <= 1e-6 * want.abs().max(1.0),
                    "{}",
                    r.id
                );
            }
        } else {
            assert_eq!(s, RM_ROOTS_OVERFLOW, "{}", r.id);
        }
    }
    assert!(exact >= 80, "{exact}");
}

#[test]
fn isolate_and_refine() {
    let c = [1i64, -3, 0, 1];
    let mut pairs = [0.0f64; 8];
    let mut k = 0usize;
    // SAFETY: valid buffers.
    let s = unsafe {
        rm_roots_isolate_real_roots(c.as_ptr(), 4, pairs.as_mut_ptr(), 4, &mut k, null_mut())
    };
    assert_eq!((s, k), (RM_ROOTS_OK, 3));
    let mut out = [RmRootsRefined::default(); 4];
    let mut m = 0usize;
    // SAFETY: valid buffers.
    let s = unsafe {
        rm_roots_refine_real_roots(
            c.as_ptr(),
            4,
            pairs.as_ptr(),
            k,
            1e-12,
            out.as_mut_ptr(),
            4,
            &mut m,
            null_mut(),
        )
    };
    assert_eq!((s, m), (RM_ROOTS_OK, 3));
    assert!((out[0].root + 1.879385241571817).abs() < 1e-9);
}

#[test]
fn invalid_and_null_inputs() {
    let mut out = 7u32;
    let mut d = std::mem::MaybeUninit::<RmRootsError<f64>>::uninit();
    // Degree 31 is invalid input; status 3 and a reason in the detail.
    let big = [1i64; 33];
    // SAFETY: valid buffers.
    let s = unsafe { rm_roots_count_real_roots(big.as_ptr(), 33, &mut out, d.as_mut_ptr()) };
    assert_eq!((s, out), (RM_ROOTS_INVALID_INPUT, 7));
    // SAFETY: the call wrote the detail.
    assert_eq!(unsafe { d.assume_init() }.status, RM_ROOTS_INVALID_INPUT);
    // SAFETY: null checks only.
    assert_eq!(
        unsafe { rm_roots_count_real_roots(null(), 3, &mut out, null_mut()) },
        RM_ROOTS_NULL_POINTER
    );
    // SAFETY: null checks only.
    assert_eq!(
        unsafe { rm_roots_count_real_roots(big.as_ptr(), 3, null_mut(), null_mut()) },
        RM_ROOTS_NULL_POINTER
    );
    // A buffer that is too small is invalid input.
    let c = [1i64, -3, 0, 1];
    let mut k = 0usize;
    let mut o = [RmRootsRefined::default(); 1];
    // SAFETY: valid buffers.
    assert_eq!(
        unsafe { rm_roots_real_roots(c.as_ptr(), 4, o.as_mut_ptr(), 1, &mut k, null_mut()) },
        RM_ROOTS_INVALID_INPUT
    );
}
