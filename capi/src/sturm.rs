//! C exports for exact real root counts and isolation (module `sturm` of the core crate).
//!
//! Coefficients are an `int64_t` array with its length, constant term first. Each export
//! returns a status and writes an optional `rm_roots_error` detail, like the solver exports.
use crate::{
    RM_ROOTS_INVALID_INPUT, RM_ROOTS_NULL_POINTER, RM_ROOTS_OK, RM_ROOTS_OVERFLOW, RM_ROOTS_PANIC,
    RmRootsError, reason_bytes, with_detail,
};
use ricemath_roots::sturm::{self, RefinedRoot, SturmError};

/// One refined real root: the root and the width of its final bracket.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmRootsRefined {
    /// Root estimate.
    pub root: f64,
    /// Width of the final bracket.
    pub width: f64,
}

// A null pointer is allowed only for an empty slice (length zero).
unsafe fn slice<'a, T>(p: *const T, n: usize) -> Option<&'a [T]> {
    if n == 0 {
        return Some(&[]);
    }
    if p.is_null() {
        return None;
    }
    // SAFETY: the caller guarantees p is valid for n reads.
    Some(unsafe { core::slice::from_raw_parts(p, n) })
}

// Writes `v` at element `i` of the buffer `p`.
unsafe fn put<T>(p: *mut T, i: usize, v: T) {
    // SAFETY: the caller guarantees element i is inside the buffer.
    let q = unsafe { p.add(i) };
    // SAFETY: q is valid and aligned for one write.
    unsafe { q.write(v) };
}

fn map_err(data: &mut RmRootsError<f64>, e: SturmError) -> i32 {
    match e {
        SturmError::InvalidInput { reason } => {
            data.reason = reason_bytes(reason);
            RM_ROOTS_INVALID_INPUT
        }
        SturmError::Overflow => RM_ROOTS_OVERFLOW,
        _ => crate::RM_ROOTS_UNKNOWN_ERROR,
    }
}

// Runs body behind catch_unwind, mapping its result to a status.
fn guard(
    detail: *mut RmRootsError<f64>,
    body: impl FnOnce(&mut RmRootsError<f64>) -> Result<i32, SturmError>,
) -> i32 {
    // SAFETY: the callers of the exports guarantee valid detail storage.
    unsafe {
        with_detail(detail, |data| {
            match std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| body(data))) {
                Ok(Ok(s)) => s,
                Ok(Err(e)) => map_err(data, e),
                Err(_) => RM_ROOTS_PANIC,
            }
        })
    }
}

// Writes the count of `call` over the coefficient array to `out`.
unsafe fn count_one(
    c: *const i64,
    n: usize,
    out: *mut u32,
    detail: *mut RmRootsError<f64>,
    call: fn(&[i64]) -> Result<usize, SturmError>,
) -> i32 {
    guard(detail, |_| {
        // SAFETY: pointer contract of the export.
        let Some(c) = (unsafe { slice(c, n) }) else {
            return Ok(RM_ROOTS_NULL_POINTER);
        };
        if out.is_null() {
            return Ok(RM_ROOTS_NULL_POINTER);
        }
        let v = call(c)?;
        // SAFETY: non-null checked above; writable by the export contract.
        unsafe { out.write(u32::try_from(v).map_err(|_| SturmError::Overflow)?) };
        Ok(RM_ROOTS_OK)
    })
}

/// Counts the distinct real roots of the polynomial.
/// # Safety
/// `c` must be valid for `n` reads (null only when `n` is 0); non-null `out` and `detail`
/// must be aligned and writable without races. Null `out` returns 5.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_roots_count_real_roots(
    c: *const i64,
    n: usize,
    out: *mut u32,
    detail: *mut RmRootsError<f64>,
) -> i32 {
    // SAFETY: the caller guarantees the pointer contracts.
    unsafe { count_one(c, n, out, detail, sturm::count_real_roots) }
}

/// Counts the distinct positive real roots.
/// # Safety
/// As for `rm_roots_count_real_roots`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_roots_count_positive_roots(
    c: *const i64,
    n: usize,
    out: *mut u32,
    detail: *mut RmRootsError<f64>,
) -> i32 {
    // SAFETY: the caller guarantees the pointer contracts.
    unsafe { count_one(c, n, out, detail, sturm::count_positive_roots) }
}

/// Counts the distinct negative real roots.
/// # Safety
/// As for `rm_roots_count_real_roots`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_roots_count_negative_roots(
    c: *const i64,
    n: usize,
    out: *mut u32,
    detail: *mut RmRootsError<f64>,
) -> i32 {
    // SAFETY: the caller guarantees the pointer contracts.
    unsafe { count_one(c, n, out, detail, sturm::count_negative_roots) }
}

/// Writes 1 in `out` when the polynomial has a multiple root, else 0.
/// # Safety
/// As for `rm_roots_count_real_roots`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_roots_has_multiple_root(
    c: *const i64,
    n: usize,
    out: *mut i32,
    detail: *mut RmRootsError<f64>,
) -> i32 {
    guard(detail, |_| {
        // SAFETY: pointer contract of the export.
        let Some(c) = (unsafe { slice(c, n) }) else {
            return Ok(RM_ROOTS_NULL_POINTER);
        };
        if out.is_null() {
            return Ok(RM_ROOTS_NULL_POINTER);
        }
        // SAFETY: non-null checked above; writable by the export contract.
        unsafe { out.write(i32::from(sturm::has_multiple_root(c)?)) };
        Ok(RM_ROOTS_OK)
    })
}

/// Writes the number of sign changes of the coefficient sequence (Descartes' rule).
/// # Safety
/// As for `rm_roots_count_real_roots`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_roots_sign_changes(
    c: *const i64,
    n: usize,
    out: *mut u32,
    detail: *mut RmRootsError<f64>,
) -> i32 {
    guard(detail, |_| {
        // SAFETY: pointer contract of the export.
        let Some(c) = (unsafe { slice(c, n) }) else {
            return Ok(RM_ROOTS_NULL_POINTER);
        };
        if out.is_null() {
            return Ok(RM_ROOTS_NULL_POINTER);
        }
        let v = u32::try_from(sturm::sign_changes(c)).map_err(|_| SturmError::Overflow)?;
        // SAFETY: non-null checked above; writable by the export contract.
        unsafe { out.write(v) };
        Ok(RM_ROOTS_OK)
    })
}

/// Writes a bound B so that every real root x has |x| < B.
/// # Safety
/// As for `rm_roots_count_real_roots`; `out` is a `double`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_roots_root_bound(
    c: *const i64,
    n: usize,
    out: *mut f64,
    detail: *mut RmRootsError<f64>,
) -> i32 {
    guard(detail, |_| {
        // SAFETY: pointer contract of the export.
        let Some(c) = (unsafe { slice(c, n) }) else {
            return Ok(RM_ROOTS_NULL_POINTER);
        };
        if out.is_null() {
            return Ok(RM_ROOTS_NULL_POINTER);
        }
        // SAFETY: non-null checked above; writable by the export contract.
        unsafe { out.write(sturm::root_bound(c)?) };
        Ok(RM_ROOTS_OK)
    })
}

/// Counts the distinct real roots of `num/den` (two coefficient arrays).
/// # Safety
/// Both arrays must be valid for their lengths; `out` and `detail` as for the other counts.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_roots_count_real_roots_rational(
    num: *const i64,
    num_n: usize,
    den: *const i64,
    den_n: usize,
    out: *mut u32,
    detail: *mut RmRootsError<f64>,
) -> i32 {
    guard(detail, |_| {
        let (Some(a), Some(b)) = (
            // SAFETY: pointer contract of the export.
            unsafe { slice(num, num_n) },
            // SAFETY: pointer contract of the export.
            unsafe { slice(den, den_n) },
        ) else {
            return Ok(RM_ROOTS_NULL_POINTER);
        };
        if out.is_null() {
            return Ok(RM_ROOTS_NULL_POINTER);
        }
        let v = sturm::count_real_roots_rational(a, b)?;
        // SAFETY: non-null checked above; writable by the export contract.
        unsafe { out.write(u32::try_from(v).map_err(|_| SturmError::Overflow)?) };
        Ok(RM_ROOTS_OK)
    })
}

/// Counts the distinct real roots in the interval (a, b], with a = `a_num/a_den`, b = `b_num/b_den`.
/// # Safety
/// As for `rm_roots_count_real_roots`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_roots_count_real_roots_in(
    c: *const i64,
    n: usize,
    a_num: i64,
    a_den: i64,
    b_num: i64,
    b_den: i64,
    out: *mut u32,
    detail: *mut RmRootsError<f64>,
) -> i32 {
    guard(detail, |_| {
        // SAFETY: pointer contract of the export.
        let Some(c) = (unsafe { slice(c, n) }) else {
            return Ok(RM_ROOTS_NULL_POINTER);
        };
        if out.is_null() {
            return Ok(RM_ROOTS_NULL_POINTER);
        }
        let v = sturm::count_real_roots_in(c, a_num, a_den, b_num, b_den)?;
        // SAFETY: non-null checked above; writable by the export contract.
        unsafe { out.write(u32::try_from(v).map_err(|_| SturmError::Overflow)?) };
        Ok(RM_ROOTS_OK)
    })
}

/// Counts the distinct real roots of `num/den` in the interval (a, b].
/// # Safety
/// As for `rm_roots_count_real_roots_rational`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_roots_count_real_roots_in_rational(
    num: *const i64,
    num_n: usize,
    den: *const i64,
    den_n: usize,
    a_num: i64,
    a_den: i64,
    b_num: i64,
    b_den: i64,
    out: *mut u32,
    detail: *mut RmRootsError<f64>,
) -> i32 {
    guard(detail, |_| {
        let (Some(a), Some(b)) = (
            // SAFETY: pointer contract of the export.
            unsafe { slice(num, num_n) },
            // SAFETY: pointer contract of the export.
            unsafe { slice(den, den_n) },
        ) else {
            return Ok(RM_ROOTS_NULL_POINTER);
        };
        if out.is_null() {
            return Ok(RM_ROOTS_NULL_POINTER);
        }
        let v = sturm::count_real_roots_in_rational(a, b, a_num, a_den, b_num, b_den)?;
        // SAFETY: non-null checked above; writable by the export contract.
        unsafe { out.write(u32::try_from(v).map_err(|_| SturmError::Overflow)?) };
        Ok(RM_ROOTS_OK)
    })
}

/// Isolates the real roots: writes `*count` pairs (lo, hi) as 2*count doubles into `pairs`
/// (capacity `cap` pairs). Each interval is (lo, hi] and holds one root.
/// # Safety
/// `pairs` must be valid for `2*cap` writes (null only when `cap` is 0); `count` is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_roots_isolate_real_roots(
    c: *const i64,
    n: usize,
    pairs: *mut f64,
    cap: usize,
    count: *mut usize,
    detail: *mut RmRootsError<f64>,
) -> i32 {
    guard(detail, |_| {
        // SAFETY: pointer contract of the export.
        let Some(c) = (unsafe { slice(c, n) }) else {
            return Ok(RM_ROOTS_NULL_POINTER);
        };
        if count.is_null() || (cap > 0 && pairs.is_null()) {
            return Ok(RM_ROOTS_NULL_POINTER);
        }
        let mut buf = [(0.0f64, 0.0f64); sturm::MAX_DEGREE];
        let k = sturm::isolate_real_roots(c, &mut buf)?;
        if k > cap {
            return Err(SturmError::InvalidInput {
                reason: "output buffer too small",
            });
        }
        for (i, &(lo, hi)) in buf.iter().take(k).enumerate() {
            // SAFETY: index below the checked capacity.
            unsafe { put(pairs, 2 * i, lo) };
            // SAFETY: index below the checked capacity.
            unsafe { put(pairs, 2 * i + 1, hi) };
        }
        // SAFETY: non-null checked above; writable by the export contract.
        unsafe { count.write(k) };
        Ok(RM_ROOTS_OK)
    })
}

/// Refines isolating intervals (`m` pairs of doubles) to the relative tolerance `tolerance`.
/// # Safety
/// `pairs` valid for `2*m` reads; `out` valid for `cap` writes; `count` writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_roots_refine_real_roots(
    c: *const i64,
    n: usize,
    pairs: *const f64,
    m: usize,
    tolerance: f64,
    out: *mut RmRootsRefined,
    cap: usize,
    count: *mut usize,
    detail: *mut RmRootsError<f64>,
) -> i32 {
    guard(detail, |_| {
        let (Some(c), Some(p)) = (
            // SAFETY: pointer contract of the export.
            unsafe { slice(c, n) },
            // SAFETY: pointer contract of the export.
            unsafe { slice(pairs, m.saturating_mul(2)) },
        ) else {
            return Ok(RM_ROOTS_NULL_POINTER);
        };
        if count.is_null() || (cap > 0 && out.is_null()) {
            return Ok(RM_ROOTS_NULL_POINTER);
        }
        if m > sturm::MAX_DEGREE || cap < m {
            return Err(SturmError::InvalidInput {
                reason: "interval count or output buffer",
            });
        }
        let mut iv = [(0.0f64, 0.0f64); sturm::MAX_DEGREE];
        for (slot, w) in iv.iter_mut().zip(p.chunks_exact(2)) {
            if let [lo, hi] = *w {
                *slot = (lo, hi);
            }
        }
        let mut buf = [RefinedRoot {
            root: 0.0,
            width: 0.0,
        }; sturm::MAX_DEGREE];
        let k = sturm::refine_real_roots(c, iv.get(..m).unwrap_or(&[]), tolerance, &mut buf)?;
        for (i, r) in buf.iter().take(k).enumerate() {
            // SAFETY: index below the checked capacity.
            unsafe {
                put(
                    out,
                    i,
                    RmRootsRefined {
                        root: r.root,
                        width: r.width,
                    },
                );
            }
        }
        // SAFETY: non-null checked above; writable by the export contract.
        unsafe { count.write(k) };
        Ok(RM_ROOTS_OK)
    })
}

/// Finds all distinct real roots (isolation, then refinement), in increasing order.
/// # Safety
/// `out` valid for `cap` writes; `count` writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_roots_real_roots(
    c: *const i64,
    n: usize,
    out: *mut RmRootsRefined,
    cap: usize,
    count: *mut usize,
    detail: *mut RmRootsError<f64>,
) -> i32 {
    guard(detail, |_| {
        // SAFETY: pointer contract of the export.
        let Some(c) = (unsafe { slice(c, n) }) else {
            return Ok(RM_ROOTS_NULL_POINTER);
        };
        if count.is_null() || (cap > 0 && out.is_null()) {
            return Ok(RM_ROOTS_NULL_POINTER);
        }
        let mut buf = [RefinedRoot {
            root: 0.0,
            width: 0.0,
        }; sturm::MAX_DEGREE];
        let k = sturm::real_roots(c, &mut buf)?;
        if k > cap {
            return Err(SturmError::InvalidInput {
                reason: "output buffer too small",
            });
        }
        for (i, r) in buf.iter().take(k).enumerate() {
            // SAFETY: index below the checked capacity.
            unsafe {
                put(
                    out,
                    i,
                    RmRootsRefined {
                        root: r.root,
                        width: r.width,
                    },
                );
            }
        }
        // SAFETY: non-null checked above; writable by the export contract.
        unsafe { count.write(k) };
        Ok(RM_ROOTS_OK)
    })
}
