//! Exports for the exact count and isolation of real roots (module `sturm` of the core crate).
//! Integers pass as `i64` (a `BigInt` in JavaScript); the buffers are fixed and static.

use core::cell::UnsafeCell;
use ricemath_roots_capi::{
    RM_ROOTS_INVALID_INPUT, RmRootsRefined, rm_roots_count_negative_roots,
    rm_roots_count_positive_roots, rm_roots_count_real_roots, rm_roots_count_real_roots_in,
    rm_roots_count_real_roots_in_rational, rm_roots_count_real_roots_rational,
    rm_roots_has_multiple_root, rm_roots_isolate_real_roots, rm_roots_real_roots,
    rm_roots_refine_real_roots, rm_roots_root_bound, rm_roots_sign_changes,
};

/// Highest number of coefficients (degree 30).
const COEFFS: usize = 31;
/// Highest number of roots.
const ROOTS: usize = 30;

#[repr(C)]
struct Buffers {
    coefficients: [i64; COEFFS],
    denominators: [i64; COEFFS],
    pairs: [f64; 2 * ROOTS],
    refined: [RmRootsRefined; ROOTS],
    count: usize,
    value: f64,
    flag: i32,
}

struct Storage(UnsafeCell<Buffers>);
// SAFETY: each instance has one thread; native callers must serialize all access.
unsafe impl Sync for Storage {}
// SAFETY: the buffers hold only integers and floats; zero is valid for every field.
static BUF: Storage = Storage(UnsafeCell::new(unsafe { core::mem::zeroed() }));

macro_rules! field {
    ($name:ident) => {
        // SAFETY: only an address is formed; the static lives for the whole run.
        unsafe { core::ptr::addr_of_mut!((*BUF.0.get()).$name) }
    };
}

fn coefficients() -> *mut i64 {
    field!(coefficients).cast()
}
fn denominators() -> *mut i64 {
    field!(denominators).cast()
}
fn pairs() -> *mut f64 {
    field!(pairs).cast()
}
fn refined() -> *mut RmRootsRefined {
    field!(refined).cast()
}
fn count() -> *mut usize {
    field!(count)
}
fn value() -> *mut f64 {
    field!(value)
}
fn flag() -> *mut i32 {
    field!(flag)
}

/// Returns the address of a buffer: 0 coefficients (31 i64), 1 denominators (31 i64), 2 interval
/// pairs (60 f64), 3 refined roots (30 pairs of f64: root, width), 4 count (one u32), 5 float
/// result (one f64), 6 integer flag (one i32). An unknown index gives 0.
#[unsafe(no_mangle)]
pub extern "C" fn rm_roots_wasm_sturm_ptr(which: u32) -> u32 {
    let p = match which {
        0 => field!(coefficients).cast::<u8>(),
        1 => field!(denominators).cast::<u8>(),
        2 => field!(pairs).cast::<u8>(),
        3 => field!(refined).cast::<u8>(),
        4 => field!(count).cast::<u8>(),
        5 => field!(value).cast::<u8>(),
        6 => field!(flag).cast::<u8>(),
        _ => return 0,
    };
    super::addr32(p as usize)
}

/// One count function on `n` coefficients (1 to 31) of the coefficient buffer; `op` is 0 all real
/// roots, 1 positive, 2 negative, 3 sign changes, 4 roots in `(a, b]` (`a_num / a_den`,
/// `b_num / b_den`), 5 rational (denominators in the denominator buffer), 6 rational in
/// `(a, b]`. The count goes to the count word. Status 3 for a bad `n` or `op`.
#[unsafe(no_mangle)]
pub extern "C" fn rm_roots_wasm_sturm_count(
    op: u32,
    n: u32,
    a_num: i64,
    a_den: i64,
    b_num: i64,
    b_den: i64,
) -> i32 {
    let n = n as usize;
    if n > COEFFS {
        return RM_ROOTS_INVALID_INPUT;
    }
    let (c, d, out) = (coefficients(), denominators(), count().cast::<u32>());
    // SAFETY: the buffers hold 31 values, `n` is at most 31, the count word is writable and
    // aligned for u32 (it is the first half of a usize on a little-endian target).
    unsafe {
        match op {
            0 => rm_roots_count_real_roots(c, n, out, core::ptr::null_mut()),
            1 => rm_roots_count_positive_roots(c, n, out, core::ptr::null_mut()),
            2 => rm_roots_count_negative_roots(c, n, out, core::ptr::null_mut()),
            3 => rm_roots_sign_changes(c, n, out, core::ptr::null_mut()),
            4 => rm_roots_count_real_roots_in(
                c,
                n,
                a_num,
                a_den,
                b_num,
                b_den,
                out,
                core::ptr::null_mut(),
            ),
            5 => rm_roots_count_real_roots_rational(c, n, d, n, out, core::ptr::null_mut()),
            6 => rm_roots_count_real_roots_in_rational(
                c,
                n,
                d,
                n,
                a_num,
                a_den,
                b_num,
                b_den,
                out,
                core::ptr::null_mut(),
            ),
            _ => RM_ROOTS_INVALID_INPUT,
        }
    }
}

/// Tests for a repeated root of the `n` coefficients; the answer (0 or 1) goes to the flag word.
#[unsafe(no_mangle)]
pub extern "C" fn rm_roots_wasm_sturm_has_multiple_root(n: u32) -> i32 {
    let n = n as usize;
    if n > COEFFS {
        return RM_ROOTS_INVALID_INPUT;
    }
    // SAFETY: the buffers hold 31 values and `n` is at most 31; the flag is writable.
    unsafe { rm_roots_has_multiple_root(coefficients(), n, flag(), core::ptr::null_mut()) }
}

/// The root bound of the `n` coefficients, into the float word.
#[unsafe(no_mangle)]
pub extern "C" fn rm_roots_wasm_sturm_root_bound(n: u32) -> i32 {
    let n = n as usize;
    if n > COEFFS {
        return RM_ROOTS_INVALID_INPUT;
    }
    // SAFETY: the buffers hold 31 values and `n` is at most 31; the float word is writable.
    unsafe { rm_roots_root_bound(coefficients(), n, value(), core::ptr::null_mut()) }
}

/// Isolating intervals of the `n` coefficients into the pair buffer; the count goes to the count word.
#[unsafe(no_mangle)]
pub extern "C" fn rm_roots_wasm_sturm_isolate(n: u32) -> i32 {
    let n = n as usize;
    if n > COEFFS {
        return RM_ROOTS_INVALID_INPUT;
    }
    // SAFETY: the pair buffer holds 30 pairs; the count word is writable.
    unsafe {
        rm_roots_isolate_real_roots(
            coefficients(),
            n,
            pairs(),
            ROOTS,
            count(),
            core::ptr::null_mut(),
        )
    }
}

/// Refines `m` intervals of the pair buffer (at most 30) for the `n` coefficients, into the refined buffer.
#[unsafe(no_mangle)]
pub extern "C" fn rm_roots_wasm_sturm_refine(n: u32, m: u32, tolerance: f64) -> i32 {
    let (n, m) = (n as usize, m as usize);
    if n > COEFFS || m > ROOTS {
        return RM_ROOTS_INVALID_INPUT;
    }
    // SAFETY: the buffers hold 31 coefficients, 30 pairs and 30 refined roots; the count is writable.
    unsafe {
        rm_roots_refine_real_roots(
            coefficients(),
            n,
            pairs(),
            m,
            tolerance,
            refined(),
            ROOTS,
            count(),
            core::ptr::null_mut(),
        )
    }
}

/// All real roots of the `n` coefficients, into the refined buffer; the count goes to the count word.
#[unsafe(no_mangle)]
pub extern "C" fn rm_roots_wasm_sturm_real_roots(n: u32) -> i32 {
    let n = n as usize;
    if n > COEFFS {
        return RM_ROOTS_INVALID_INPUT;
    }
    // SAFETY: the buffers hold 31 coefficients and 30 refined roots; the count is writable.
    unsafe {
        rm_roots_real_roots(
            coefficients(),
            n,
            refined(),
            ROOTS,
            count(),
            core::ptr::null_mut(),
        )
    }
}
