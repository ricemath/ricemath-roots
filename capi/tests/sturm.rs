//! C boundary tests for the real root count exports, against `tests/fixtures_sturm/sturm.tsv`
//! (read in place) with the tolerance of `tests/sturm.rs`.
use core::error::Error;
use core::mem::MaybeUninit;
use core::ptr::{null, null_mut};
use ricemath_roots_capi::*;

type Res<T> = Result<T, Box<dyn Error>>;

const TSV: &str = include_str!("../../tests/fixtures_sturm/sturm.tsv");

struct Row {
    id: String,
    c: Vec<i64>,
    count: u32,
    roots: Vec<f64>,
    ivs: Vec<([i64; 4], u32)>,
}

fn parse_row(l: &str) -> Res<Row> {
    let f: Vec<&str> = l.split('\t').collect();
    let col = |i: usize| f.get(i).copied().ok_or("missing column");
    let mut ivs = Vec::new();
    for s in col(5)?.split(';') {
        let (e, n) = s.split_once(':').ok_or("interval")?;
        let (a, b) = e.split_once(',').ok_or("interval")?;
        let (an, ad) = a.split_once('/').ok_or("interval")?;
        let (bn, bd) = b.split_once('/').ok_or("interval")?;
        ivs.push((
            [an.parse()?, ad.parse()?, bn.parse()?, bd.parse()?],
            n.parse()?,
        ));
    }
    let mut c = Vec::new();
    for x in col(2)?.split(',') {
        c.push(x.parse()?);
    }
    let mut roots = Vec::new();
    for x in col(4)?.split(';').filter(|x| !x.is_empty()) {
        roots.push(x.parse()?);
    }
    Ok(Row {
        id: col(0)?.into(),
        c,
        count: col(3)?.parse()?,
        roots,
        ivs,
    })
}

fn rows() -> Res<Vec<Row>> {
    TSV.lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(parse_row)
        .collect()
}

#[test]
fn fixture_counts_and_roots() -> Res<()> {
    let mut exact = 0;
    for r in rows()? {
        let mut out = 0u32;
        // SAFETY: valid buffers for every pointer.
        let s =
            unsafe { rm_roots_count_real_roots(r.c.as_ptr(), r.c.len(), &raw mut out, null_mut()) };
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
                    &raw mut out,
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
                &raw mut k,
                null_mut(),
            )
        };
        if s == RM_ROOTS_OK {
            assert_eq!(k, r.roots.len(), "{}", r.id);
            for (got, want) in buf.get(..k).ok_or("k")?.iter().zip(&r.roots) {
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
    Ok(())
}

#[test]
fn isolate_and_refine() -> Res<()> {
    let c = [1i64, -3, 0, 1];
    let mut pairs = [0.0f64; 8];
    let mut k = 0usize;
    // SAFETY: valid buffers.
    let s = unsafe {
        rm_roots_isolate_real_roots(c.as_ptr(), 4, pairs.as_mut_ptr(), 4, &raw mut k, null_mut())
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
            &raw mut m,
            null_mut(),
        )
    };
    assert_eq!((s, m), (RM_ROOTS_OK, 3));
    assert!((out.first().ok_or("root")?.root + 1.879_385_241_571_817).abs() < 1e-9);
    Ok(())
}

#[test]
fn invalid_and_null_inputs() {
    let mut out = 7u32;
    let mut d = MaybeUninit::<RmRootsError<f64>>::uninit();
    // Degree 31 is invalid input; status 3 and a reason in the detail.
    let big = [1i64; 33];
    // SAFETY: valid buffers.
    let s = unsafe { rm_roots_count_real_roots(big.as_ptr(), 33, &raw mut out, d.as_mut_ptr()) };
    assert_eq!((s, out), (RM_ROOTS_INVALID_INPUT, 7));
    // SAFETY: the call wrote the detail.
    let det = unsafe { d.assume_init() };
    assert_eq!(det.status, RM_ROOTS_INVALID_INPUT);
    // SAFETY: null checks only.
    let s = unsafe { rm_roots_count_real_roots(null(), 3, &raw mut out, null_mut()) };
    assert_eq!(s, RM_ROOTS_NULL_POINTER);
    // SAFETY: null checks only.
    let s = unsafe { rm_roots_count_real_roots(big.as_ptr(), 3, null_mut(), null_mut()) };
    assert_eq!(s, RM_ROOTS_NULL_POINTER);
    // A buffer that is too small is invalid input.
    let c = [1i64, -3, 0, 1];
    let mut k = 0usize;
    let mut o = [RmRootsRefined::default(); 1];
    // SAFETY: valid buffers.
    let s =
        unsafe { rm_roots_real_roots(c.as_ptr(), 4, o.as_mut_ptr(), 1, &raw mut k, null_mut()) };
    assert_eq!(s, RM_ROOTS_INVALID_INPUT);
}
