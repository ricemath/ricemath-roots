//! Optional catalog callbacks for binding tests; not part of the C API or its header.

#[path = "../../tests/common/mod.rs"]
#[expect(
    dead_code,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::expect_used,
    reason = "shared test catalog and replay helpers are only partly used here"
)]
mod common;
use core::ffi::c_void;
use ricemath_roots::Float;
use std::sync::OnceLock;

static CATALOG: OnceLock<Vec<common::Problem>> = OnceLock::new();

fn catalog() -> &'static [common::Problem] {
    CATALOG.get_or_init(common::catalog)
}

/// Return the number of test problems, or zero if catalog initialization panics.
#[unsafe(no_mangle)]
pub extern "C" fn rm_roots_catalog_len() -> u32 {
    std::panic::catch_unwind(|| u32::try_from(catalog().len()).unwrap_or(0)).unwrap_or(0)
}

// SAFETY contract: a non-null ctx points to an aligned, readable u32 problem index.
unsafe fn evaluate(ctx: *mut c_void, x: f64) -> [f64; 3] {
    std::panic::catch_unwind(|| {
        if ctx.is_null() {
            return [f64::NAN; 3];
        }
        // SAFETY: the caller guarantees a readable, aligned u32 at non-null ctx.
        let index = unsafe { ctx.cast::<u32>().read() };
        catalog().get(index as usize).map_or([f64::NAN; 3], |p| {
            [
                p.f(x),
                p.d1(x).unwrap_or(f64::NAN),
                p.d2(x).unwrap_or(f64::NAN),
            ]
        })
    })
    .unwrap_or([f64::NAN; 3])
}

macro_rules! callbacks {
    ($t:ty, $f:ident, $fd1:ident, $fd2:ident) => {
        /// Evaluate a catalog function, returning NaN for null ctx or an invalid index.
        ///
        /// # Safety
        /// Non-null ctx must point to an aligned, readable u32 problem index.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(x: $t, ctx: *mut c_void) -> $t {
            // SAFETY: ctx follows the callback's documented contract.
            let [value, _, _] = unsafe { evaluate(ctx, f64::from(x)) };
            <$t>::from_f64(value)
        }

        /// Evaluate a catalog function and its first derivative.
        ///
        /// # Safety
        /// Non-null ctx must point to an aligned, readable u32 problem index.
        /// Output pointers must be aligned and writable when non-null.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $fd1(x: $t, ctx: *mut c_void, value: *mut $t, d1: *mut $t) {
            // SAFETY: ctx and outputs follow this callback's documented contract.
            unsafe { $fd2(x, ctx, value, d1, core::ptr::null_mut()) };
        }

        /// Evaluate a catalog function and both derivatives, using NaN when unavailable.
        ///
        /// # Safety
        /// Non-null ctx must point to an aligned, readable u32 problem index.
        /// Output pointers must be aligned and writable when non-null.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $fd2(
            x: $t,
            ctx: *mut c_void,
            value: *mut $t,
            d1: *mut $t,
            d2: *mut $t,
        ) {
            // SAFETY: ctx follows the callback's documented contract.
            let values = unsafe { evaluate(ctx, f64::from(x)) };
            for (pointer, result) in [value, d1, d2].into_iter().zip(values) {
                if !pointer.is_null() {
                    // SAFETY: non-null output pointers are aligned and writable by contract.
                    unsafe { pointer.write(<$t>::from_f64(result)) };
                }
            }
        }
    };
}
callbacks!(
    f64,
    rm_roots_catalog_f,
    rm_roots_catalog_fd1,
    rm_roots_catalog_fd2
);
callbacks!(
    f32,
    rm_roots_catalog_f_f32,
    rm_roots_catalog_fd1_f32,
    rm_roots_catalog_fd2_f32
);
