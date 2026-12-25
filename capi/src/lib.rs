//! C types and allocation-free C boundary wrappers for root finding.
#[cfg(feature = "catalog")]
pub mod catalog;
mod sturm;
use core::ffi::{CStr, c_char, c_void};
use ricemath_roots::{Error, Float, Options, Root, Stop};
pub use sturm::*;
/// C solver tolerances and iteration limit.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmRootsOptions<T> {
    /// Absolute tolerance.
    pub xtol: T,
    /// Relative tolerance.
    pub rtol: T,
    /// Maximum iterations.
    pub max_iter: u32,
}
/// C solver result, including a partial result at the iteration limit.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmRootsResult<T> {
    /// Best root estimate.
    pub root: T,
    /// Function value, or NaN for an iteration limit.
    pub value: T,
    /// Lower bracket end.
    pub lo: T,
    /// Upper bracket end.
    pub hi: T,
    /// Iteration count.
    pub iterations: u32,
    /// Callback count.
    pub evaluations: u32,
    /// Stop code.
    pub stop: i32,
}
/// C bracket expansion result.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmRootsBracket<T> {
    /// Lower bracket end.
    pub lo: T,
    /// Upper bracket end.
    pub hi: T,
    /// Value at the lower end.
    pub f_lo: T,
    /// Value at the upper end.
    pub f_hi: T,
    /// Callback count.
    pub evaluations: u32,
}
/// Optional error data, written once before returning for every status, including 5.
/// All six floats start as NaN and all 64 reason bytes as zero. Status 1 fills
/// lo, hi, `f_lo`, `f_hi`; 2 fills x, value; 3 copies at most 63 reason bytes followed
/// by zero; 4 fills x = best and lo, hi = bracket. Statuses 0, 5, 6, 7 fill only status.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmRootsError<T> {
    /// Returned status code.
    pub status: i32,
    /// Nonfinite argument, or best estimate at the iteration limit.
    pub x: T,
    /// Nonfinite callback value.
    pub value: T,
    /// Lower bracket end.
    pub lo: T,
    /// Upper bracket end.
    pub hi: T,
    /// Value at the lower end when no sign change exists.
    pub f_lo: T,
    /// Value at the upper end when no sign change exists.
    pub f_hi: T,
    /// Core reason text, truncated to 63 bytes and terminated by zero.
    pub reason: [c_char; 64],
}
fn reason_bytes(text: &str) -> [c_char; 64] {
    let mut reason = [0; 64];
    for (dst, &byte) in reason.iter_mut().zip(text.as_bytes().iter().take(63)) {
        *dst = c_char::from_ne_bytes([byte]);
    }
    reason
}
// The caller guarantees that non-null detail is aligned and writable without races.
unsafe fn with_detail<T: Float>(
    detail: *mut RmRootsError<T>,
    call: impl FnOnce(&mut RmRootsError<T>) -> i32,
) -> i32 {
    let mut data = RmRootsError {
        status: 0,
        x: T::NAN,
        value: T::NAN,
        lo: T::NAN,
        hi: T::NAN,
        f_lo: T::NAN,
        f_hi: T::NAN,
        reason: [0; 64],
    };
    data.status = call(&mut data);
    if !detail.is_null() {
        // SAFETY: the caller guarantees valid exclusive storage for detail.
        unsafe { detail.write(data) };
    }
    data.status
}
/// Nullable C callback; ctx is forwarded unchanged. It must not unwind.
pub type RmRootsFn<T> = Option<unsafe extern "C" fn(x: T, ctx: *mut c_void) -> T>;
/// Nullable value/first-derivative callback; outputs start as NaN on each call.
/// ctx is forwarded unchanged. The callback must not unwind or retain output pointers.
pub type RmRootsFnD1<T> =
    Option<unsafe extern "C" fn(x: T, ctx: *mut c_void, value: *mut T, d1: *mut T)>;
/// Nullable value/first/second-derivative callback; outputs start as NaN on each call.
/// ctx is forwarded unchanged. The callback must not unwind or retain output pointers.
pub type RmRootsFnD2<T> =
    Option<unsafe extern "C" fn(x: T, ctx: *mut c_void, value: *mut T, d1: *mut T, d2: *mut T)>;
macro_rules! codes {
    ($($name:ident = $value:literal, $doc:literal;)+) => {$(
        #[doc = $doc]
        pub const $name: i32 = $value;
    )+};
}
codes! {
    RM_ROOTS_OK = 0, "Successful result.";
    RM_ROOTS_NO_SIGN_CHANGE = 1, "No sign change in the bracket.";
    RM_ROOTS_NON_FINITE_VALUE = 2, "Non-finite callback value.";
    RM_ROOTS_INVALID_INPUT = 3, "Invalid input or options.";
    RM_ROOTS_ITERATION_LIMIT = 4, "Iteration limit; partial result written.";
    RM_ROOTS_NULL_POINTER = 5, "Null required pointer or callback.";
    RM_ROOTS_PANIC = 6, "Caught Rust panic.";
    RM_ROOTS_UNKNOWN_ERROR = 7, "Unrecognized core error.";
    RM_ROOTS_OVERFLOW = 8, "Exact integer arithmetic overflowed.";
    RM_ROOTS_STOP_NONE = 0, "No successful stop reason.";
    RM_ROOTS_STOP_EXACT_ZERO = 1, "Exact zero found.";
    RM_ROOTS_STOP_TOLERANCE = 2, "Bracket meets tolerance.";
    RM_ROOTS_STOP_NO_PROGRESS = 3, "Bracket cannot shrink.";
}
fn stop_code(stop: Stop) -> i32 {
    match stop {
        Stop::ExactZero => RM_ROOTS_STOP_EXACT_ZERO,
        Stop::Tolerance => RM_ROOTS_STOP_TOLERANCE,
        Stop::NoProgress => RM_ROOTS_STOP_NO_PROGRESS,
        _ => RM_ROOTS_STOP_NONE,
    }
}
// The caller guarantees valid pointers and a callable callback, as for the exports.
unsafe fn run<T: Float, C>(
    f: Option<C>,
    options: *const RmRootsOptions<T>,
    out: *mut RmRootsResult<T>,
    detail: *mut RmRootsError<T>,
    solve: impl FnOnce(C, Options<T>) -> Result<Root<T>, Error<T>>,
) -> i32 {
    let body = |data: &mut RmRootsError<T>| {
        // SAFETY: the caller guarantees valid options and output storage; data is from with_detail.
        unsafe { run_solver(f, options, out, data, solve) }
    };
    // SAFETY: the caller guarantees valid detail storage.
    unsafe { with_detail(detail, body) }
}
// The caller guarantees valid pointers and a callable callback, as for run.
unsafe fn run_solver<T: Float, C>(
    f: Option<C>,
    options: *const RmRootsOptions<T>,
    out: *mut RmRootsResult<T>,
    data: &mut RmRootsError<T>,
    solve: impl FnOnce(C, Options<T>) -> Result<Root<T>, Error<T>>,
) -> i32 {
    let Some(f) = f else {
        return RM_ROOTS_NULL_POINTER;
    };
    if options.is_null() || out.is_null() {
        return RM_ROOTS_NULL_POINTER;
    }
    // SAFETY: non-null options points to an initialized, aligned caller value.
    let input = unsafe { *options };
    let mut o = Options::<T>::default();
    o.xtol = input.xtol;
    o.rtol = input.rtol;
    o.max_iter = input.max_iter;
    let (status, result) =
        match std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| solve(f, o))) {
            Ok(Ok(r)) => (
                RM_ROOTS_OK,
                RmRootsResult {
                    root: r.root,
                    value: r.value,
                    lo: r.bracket.0,
                    hi: r.bracket.1,
                    iterations: r.iterations,
                    evaluations: r.evaluations,
                    stop: stop_code(r.stop),
                },
            ),
            Ok(Err(
                e @ Error::IterationLimit {
                    best,
                    bracket,
                    iterations,
                    evaluations,
                },
            )) => (
                error_detail(data, e),
                RmRootsResult {
                    root: best,
                    value: T::NAN,
                    lo: bracket.0,
                    hi: bracket.1,
                    iterations,
                    evaluations,
                    stop: RM_ROOTS_STOP_NONE,
                },
            ),
            Ok(Err(e)) => {
                return error_detail(data, e);
            }
            Err(_) => return RM_ROOTS_PANIC,
        };
    // SAFETY: non-null out is aligned and writable, with no concurrent access.
    unsafe { out.write(result) };
    status
}
fn error_detail<T>(data: &mut RmRootsError<T>, error: Error<T>) -> i32 {
    match error {
        Error::NoSignChange { lo, hi, f_lo, f_hi } => {
            data.lo = lo;
            data.hi = hi;
            data.f_lo = f_lo;
            data.f_hi = f_hi;
            RM_ROOTS_NO_SIGN_CHANGE
        }
        Error::NonFiniteValue { x, value } => {
            data.x = x;
            data.value = value;
            RM_ROOTS_NON_FINITE_VALUE
        }
        Error::InvalidInput { reason } => {
            data.reason = reason_bytes(reason);
            RM_ROOTS_INVALID_INPUT
        }
        Error::IterationLimit { best, bracket, .. } => {
            data.x = best;
            data.lo = bracket.0;
            data.hi = bracket.1;
            RM_ROOTS_ITERATION_LIMIT
        }
        _ => RM_ROOTS_UNKNOWN_ERROR,
    }
}
macro_rules! exports {
    ($t:ty, $defaults:ident, $bisect:ident, $detail:ident) => {
        /// Writes the core default options, or returns the null-pointer status.
        /// # Safety
        /// A non-null out must be aligned and writable for one options value.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $defaults(out: *mut RmRootsOptions<$t>) -> i32 {
            if out.is_null() {
                return RM_ROOTS_NULL_POINTER;
            }
            let o = Options::<$t>::default();
            // SAFETY: the caller guarantees a valid output pointer.
            unsafe {
                out.write(RmRootsOptions {
                    xtol: o.xtol,
                    rtol: o.rtol,
                    max_iter: o.max_iter,
                })
            };
            RM_ROOTS_OK
        }
        /// Bisects a bracket; writes a result only on success or iteration limit.
        /// # Safety
        /// Non-null options must be aligned and readable; non-null out must be
        /// aligned and writable. Access must not race. The callback must accept
        /// each x and ctx, must not unwind, and must not invalidate these pointers.
        /// ctx may be null if the callback accepts it. Null required pointers return 5.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $bisect(
            f: RmRootsFn<$t>,
            ctx: *mut c_void,
            a: $t,
            b: $t,
            options: *const RmRootsOptions<$t>,
            out: *mut RmRootsResult<$t>,
        ) -> i32 {
            // SAFETY: the caller guarantees the same pointer and callback contracts.
            unsafe { $detail(f, ctx, a, b, options, out, core::ptr::null_mut()) }
        }
        /// Performs the solver call and writes optional error details for every status.
        /// # Safety
        /// The contracts of the function without `_detail` apply. Non-null detail
        /// must be aligned and writable without races, and remain valid through callbacks.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $detail(
            f: RmRootsFn<$t>,
            ctx: *mut c_void,
            a: $t,
            b: $t,
            options: *const RmRootsOptions<$t>,
            out: *mut RmRootsResult<$t>,
            detail: *mut RmRootsError<$t>,
        ) -> i32 {
            // SAFETY: the export's caller guarantees the pointer and callback contracts.
            unsafe {
                run(f, options, out, detail, |f, o| {
                    ricemath_roots::bisect(|x| f(x, ctx), a, b, &o)
                })
            }
        }
    };
}
exports!(
    f64,
    rm_roots_options_default,
    rm_roots_bisect,
    rm_roots_bisect_detail
);
exports!(
    f32,
    rm_roots_options_default_f32,
    rm_roots_bisect_f32,
    rm_roots_bisect_detail_f32
);
macro_rules! bracket_exports {
    ($t:ty; $($name:ident, $detail:ident => $solver:ident),+) => {$(
        /// Solves a bracket; writes a result only on success or iteration limit.
        /// # Safety
        /// Non-null options must be aligned and readable, and non-null out aligned
        /// and writable without races. The callback must accept x and ctx, must
        /// not unwind, and must not invalidate these pointers. ctx may be null.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(f: RmRootsFn<$t>, ctx: *mut c_void,
            a: $t, b: $t, options: *const RmRootsOptions<$t>,
            out: *mut RmRootsResult<$t>) -> i32 {
            // SAFETY: the caller guarantees the same pointer and callback contracts.
            unsafe { $detail(f, ctx, a, b, options, out, core::ptr::null_mut()) }
        }
        /// Performs the solver call and writes optional error details for every status.
        /// # Safety
        /// The contracts of the function without `_detail` apply. Non-null detail
        /// must be aligned and writable without races, and remain valid through callbacks.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $detail(f: RmRootsFn<$t>, ctx: *mut c_void,
            a: $t, b: $t, options: *const RmRootsOptions<$t>,
            out: *mut RmRootsResult<$t>, detail: *mut RmRootsError<$t>) -> i32 {
            // SAFETY: the caller guarantees valid pointers and callback access.
            unsafe { run(f, options, out, detail, |f, o| {
                ricemath_roots::$solver(|x| f(x, ctx), a, b, &o)
            }) }
        }
    )+};
}
bracket_exports!(f64; rm_roots_brent, rm_roots_brent_detail => brent, rm_roots_toms748, rm_roots_toms748_detail => toms748,
    rm_roots_chandrupatla, rm_roots_chandrupatla_detail => chandrupatla, rm_roots_itp, rm_roots_itp_detail => itp, rm_roots_ridders, rm_roots_ridders_detail => ridders);
bracket_exports!(f32; rm_roots_brent_f32, rm_roots_brent_detail_f32 => brent, rm_roots_toms748_f32, rm_roots_toms748_detail_f32 => toms748,
    rm_roots_chandrupatla_f32, rm_roots_chandrupatla_detail_f32 => chandrupatla, rm_roots_itp_f32, rm_roots_itp_detail_f32 => itp,
    rm_roots_ridders_f32, rm_roots_ridders_detail_f32 => ridders);
macro_rules! derivative_export {
    ($t:ty, $name:ident, $detail:ident, $solver:ident, $callback:ident; $($d:ident),+) => {
        /// Solves with derivatives; writes only on success or iteration limit.
        /// Missing values yield status 2; nonfinite derivatives cause bisection.
        /// # Safety
        /// Non-null options must be aligned and readable, and non-null out aligned
        /// and writable without races. The callback must accept x, ctx and writable
        /// outputs, must not retain output pointers or unwind, and must not invalidate
        /// options or out. ctx may be null if accepted by the callback.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(f: $callback<$t>, ctx: *mut c_void,
            a: $t, b: $t, x0: $t, options: *const RmRootsOptions<$t>,
            out: *mut RmRootsResult<$t>) -> i32 {
            // SAFETY: the caller guarantees the same pointer and callback contracts.
            unsafe { $detail(f, ctx, a, b, x0, options, out, core::ptr::null_mut()) }
        }
        /// Performs the solver call and writes optional error details for every status.
        /// # Safety
        /// The contracts of the function without `_detail` apply. Non-null detail
        /// must be aligned and writable without races, and remain valid through callbacks.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $detail(f: $callback<$t>, ctx: *mut c_void,
            a: $t, b: $t, x0: $t, options: *const RmRootsOptions<$t>,
            out: *mut RmRootsResult<$t>, detail: *mut RmRootsError<$t>) -> i32 {
            // SAFETY: the caller guarantees the pointer and callback contracts;
            // callback outputs are distinct writable locals for each invocation.
            unsafe { run(f, options, out, detail, |f, o| {
                ricemath_roots::$solver(|x| {
                    let mut value = <$t>::NAN;
                    $(let mut $d = <$t>::NAN;)+
                    f(x, ctx, &mut value, $(&mut $d),+);
                    (value, $($d),+)
                }, a, b, x0, &o)
            }) }
        }
    };
}
derivative_export!(f64, rm_roots_newton, rm_roots_newton_detail, newton, RmRootsFnD1; d1);
derivative_export!(f32, rm_roots_newton_f32, rm_roots_newton_detail_f32, newton, RmRootsFnD1; d1);
derivative_export!(f64, rm_roots_halley, rm_roots_halley_detail, halley, RmRootsFnD2; d1, d2);
derivative_export!(f32, rm_roots_halley_f32, rm_roots_halley_detail_f32, halley, RmRootsFnD2; d1, d2);
macro_rules! expansion_export {
    ($t:ty, $name:ident, $detail:ident) => {
        /// Expands an interval; writes a bracket only on success.
        /// # Safety
        /// Non-null out must be aligned and writable without races. The callback
        /// must accept x and ctx, must not unwind or invalidate out, and must not
        /// retain library pointers. ctx may be null if accepted by the callback.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            f: RmRootsFn<$t>,
            ctx: *mut c_void,
            a: $t,
            b: $t,
            factor: $t,
            max_steps: u32,
            out: *mut RmRootsBracket<$t>,
        ) -> i32 {
            // SAFETY: the caller guarantees the same pointer and callback contracts.
            unsafe { $detail(f, ctx, a, b, factor, max_steps, out, core::ptr::null_mut()) }
        }
        /// Performs the solver call and writes optional error details for every status.
        /// # Safety
        /// The contracts of the function without `_detail` apply. Non-null detail
        /// must be aligned and writable without races, and remain valid through callbacks.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $detail(
            f: RmRootsFn<$t>,
            ctx: *mut c_void,
            a: $t,
            b: $t,
            factor: $t,
            max_steps: u32,
            out: *mut RmRootsBracket<$t>,
            detail: *mut RmRootsError<$t>,
        ) -> i32 {
            // SAFETY: the caller guarantees writable detail storage when non-null.
            unsafe {
                with_detail(detail, |data| {
                    let Some(f) = f else {
                        return RM_ROOTS_NULL_POINTER;
                    };
                    if out.is_null() {
                        return RM_ROOTS_NULL_POINTER;
                    }
                    let result = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| {
                        // SAFETY: the caller guarantees the callback accepts x and ctx.
                        ricemath_roots::expand_bracket(|x| f(x, ctx), a, b, factor, max_steps)
                    }));
                    match result {
                        Ok(Ok(r)) => {
                            // SAFETY: out points to a writable aligned caller value.
                            {
                                out.write(RmRootsBracket {
                                    lo: r.lo,
                                    hi: r.hi,
                                    f_lo: r.f_lo,
                                    f_hi: r.f_hi,
                                    evaluations: r.evaluations,
                                });
                            }
                            RM_ROOTS_OK
                        }
                        Ok(Err(error)) => error_detail(data, error),
                        Err(_) => RM_ROOTS_PANIC,
                    }
                })
            }
        }
    };
}
expansion_export!(f64, rm_roots_expand_bracket, rm_roots_expand_bracket_detail);
expansion_export!(
    f32,
    rm_roots_expand_bracket_f32,
    rm_roots_expand_bracket_detail_f32
);
// The caller guarantees that each non-null pointer is aligned, valid for the stated count and
// free of data races. Polynomial exports: no callback; the detail is nullable.
unsafe fn poly_slice<'a, T>(p: *const T, n: usize) -> Option<&'a [T]> {
    if p.is_null() {
        return None;
    }
    // SAFETY: the caller guarantees n readable elements at non-null p.
    Some(unsafe { core::slice::from_raw_parts(p, n) })
}
unsafe fn poly_slice_mut<'a, T>(p: *mut T, n: usize) -> Option<&'a mut [T]> {
    if p.is_null() {
        return None;
    }
    // SAFETY: the caller guarantees n writable elements at non-null p.
    Some(unsafe { core::slice::from_raw_parts_mut(p, n) })
}
fn poly_guard<T: Float>(
    data: &mut RmRootsError<T>,
    body: impl FnOnce() -> Result<(), Error<T>>,
) -> i32 {
    match std::panic::catch_unwind(core::panic::AssertUnwindSafe(body)) {
        Ok(Ok(())) => RM_ROOTS_OK,
        Ok(Err(e)) => error_detail(data, e),
        Err(_) => RM_ROOTS_PANIC,
    }
}
macro_rules! polynomial_exports {
    ($t:ty, $quad:ident, $cubic:ident, $poly:ident, $errors:ident) => {
        /// Roots of `a x^2 + b x + c`; `re` and `im` hold 2 elements each.
        ///
        /// # Safety
        /// Non-null pointers must be valid for 2 elements; detail may be null.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $quad(
            a: $t,
            b: $t,
            c: $t,
            re: *mut $t,
            im: *mut $t,
            detail: *mut RmRootsError<$t>,
        ) -> i32 {
            // SAFETY: the caller guarantees valid detail storage.
            unsafe {
                with_detail(detail, |data| {
                    // SAFETY: the caller guarantees 2 writable elements.
                    let (Some(re), Some(im)) = (poly_slice_mut(re, 2), poly_slice_mut(im, 2))
                    else {
                        return RM_ROOTS_NULL_POINTER;
                    };
                    poly_guard(data, || {
                        let r = ricemath_roots::polynomial::quadratic_roots(a, b, c)?;
                        re.copy_from_slice(&r.re);
                        im.copy_from_slice(&r.im);
                        Ok(())
                    })
                })
            }
        }
        /// Roots of `a x^3 + b x^2 + c x + d`; `re` and `im` hold 3 elements each.
        ///
        /// # Safety
        /// Non-null pointers must be valid for 3 elements; detail may be null.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $cubic(
            a: $t,
            b: $t,
            c: $t,
            d: $t,
            re: *mut $t,
            im: *mut $t,
            detail: *mut RmRootsError<$t>,
        ) -> i32 {
            // SAFETY: the caller guarantees valid detail storage.
            unsafe {
                with_detail(detail, |data| {
                    // SAFETY: the caller guarantees 3 writable elements.
                    let (Some(re), Some(im)) = (poly_slice_mut(re, 3), poly_slice_mut(im, 3))
                    else {
                        return RM_ROOTS_NULL_POINTER;
                    };
                    poly_guard(data, || {
                        let r = ricemath_roots::polynomial::cubic_roots(a, b, c, d)?;
                        re.copy_from_slice(&r.re);
                        im.copy_from_slice(&r.im);
                        Ok(())
                    })
                })
            }
        }
        /// All roots of the polynomial with `count` coefficients (constant term first).
        ///
        /// # Safety
        /// `coefficients` has `count` elements, `re` and `im` have `count - 1`, `work` has
        /// `work_len` elements; `sweeps` and `detail` may be null.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $poly(
            coefficients: *const $t,
            count: usize,
            re: *mut $t,
            im: *mut $t,
            work: *mut $t,
            work_len: usize,
            max_iter: u32,
            sweeps: *mut u32,
            detail: *mut RmRootsError<$t>,
        ) -> i32 {
            // SAFETY: the caller guarantees valid detail storage.
            unsafe {
                with_detail(detail, |data| {
                    let n = count.saturating_sub(1);
                    // SAFETY: the caller guarantees the stated element counts.
                    let (Some(c), Some(re), Some(im), Some(work)) = (
                        poly_slice(coefficients, count),
                        poly_slice_mut(re, n),
                        poly_slice_mut(im, n),
                        poly_slice_mut(work, work_len),
                    ) else {
                        return RM_ROOTS_NULL_POINTER;
                    };
                    poly_guard(data, || {
                        let mut roots = vec![
                            ricemath_roots::polynomial::Complex::new(
                                <$t>::default(),
                                <$t>::default()
                            );
                            n
                        ];
                        let mut o = Options::<$t>::default();
                        o.max_iter = max_iter;
                        let result =
                            ricemath_roots::polynomial::polynomial_roots(c, &mut roots, work, &o);
                        // Partial roots are written for the iteration limit as well.
                        for ((z, r), i) in roots.iter().zip(re.iter_mut()).zip(im.iter_mut()) {
                            *r = z.re;
                            *i = z.im;
                        }
                        let s = result?;
                        if !sweeps.is_null() {
                            // SAFETY: non-null sweeps is aligned and writable.
                            sweeps.write(s);
                        }
                        Ok(())
                    })
                })
            }
        }
        /// Distance bounds of given roots of the polynomial; `errors` has `count - 1` elements.
        ///
        /// # Safety
        /// `coefficients` has `count` elements; `re`, `im` and `errors` have `count - 1`.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $errors(
            coefficients: *const $t,
            count: usize,
            re: *const $t,
            im: *const $t,
            errors: *mut $t,
            detail: *mut RmRootsError<$t>,
        ) -> i32 {
            // SAFETY: the caller guarantees valid detail storage.
            unsafe {
                with_detail(detail, |data| {
                    let n = count.saturating_sub(1);
                    // SAFETY: the caller guarantees the stated element counts.
                    let (Some(c), Some(re), Some(im), Some(errors)) = (
                        poly_slice(coefficients, count),
                        poly_slice(re, n),
                        poly_slice(im, n),
                        poly_slice_mut(errors, n),
                    ) else {
                        return RM_ROOTS_NULL_POINTER;
                    };
                    poly_guard(data, || {
                        let roots: Vec<_> = re
                            .iter()
                            .zip(im)
                            .map(|(&r, &i)| ricemath_roots::polynomial::Complex::new(r, i))
                            .collect();
                        ricemath_roots::polynomial::polynomial_root_errors(c, &roots, errors)
                    })
                })
            }
        }
    };
}
/// System callback: reads n values at `x`, writes n values (or n*n for a Jacobian) at `out`,
/// returns nonzero, or 0 when the point is not allowed. It must not unwind.
pub type RmRootsSystemFn<T> =
    Option<unsafe extern "C" fn(x: *const T, out: *mut T, ctx: *mut c_void) -> i32>;
/// C options of the system solvers; null `scale` and `step` use the defaults.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmRootsSystemOptions<T> {
    /// Residual tolerance.
    pub f_tol: T,
    /// Step tolerance.
    pub x_tol: T,
    /// Limit of calls of f.
    pub max_evals: u32,
    /// Null or n scale values above 0.
    pub scale: *const T,
    /// Null or n difference steps above 0.
    pub step: *const T,
}
/// C result of the system solvers (the root is in the caller's x buffer).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmRootsSystemResult<T> {
    /// Largest absolute residual.
    pub residual: T,
    /// Condition estimate of the scaled Jacobian.
    pub condition: T,
    /// Step count.
    pub iterations: u32,
    /// Calls of f.
    pub evaluations: u32,
    /// Calls of the Jacobian.
    pub jacobian_evaluations: u32,
    /// Stop code: 1 residual, 2 step, 3 no progress, 4 evaluation limit.
    pub stop: i32,
}
/// Most unknowns of a system.
pub const RM_ROOTS_MAX_UNKNOWNS: u32 = 50;
/// Length of the work buffer for `n` unknowns (0 for n outside 1 to 50).
#[unsafe(no_mangle)]
pub extern "C" fn rm_roots_system_work_len(n: u32) -> u32 {
    if (1..=RM_ROOTS_MAX_UNKNOWNS).contains(&n) {
        2 * n * n + 11 * n
    } else {
        0
    }
}
fn system_stop_code(stop: ricemath_roots::system::SystemStop) -> i32 {
    use ricemath_roots::system::SystemStop;
    match stop {
        SystemStop::Residual => 1,
        SystemStop::Step => 2,
        SystemStop::NoProgress => 3,
        SystemStop::EvaluationLimit => 4,
        _ => 0,
    }
}
macro_rules! system_exports {
    ($t:ty, $defaults:ident, $solve:ident, $jac:ident) => {
        /// Writes default system options (null scale and step).
        /// # Safety
        /// A non-null out must be aligned and writable for one options value.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $defaults(out: *mut RmRootsSystemOptions<$t>) -> i32 {
            if out.is_null() {
                return RM_ROOTS_NULL_POINTER;
            }
            let o = ricemath_roots::system::SystemOptions::<$t>::default();
            // SAFETY: the caller guarantees a valid output pointer.
            unsafe {
                out.write(RmRootsSystemOptions {
                    f_tol: o.f_tol,
                    x_tol: o.x_tol,
                    max_evals: o.max_evals,
                    scale: core::ptr::null(),
                    step: core::ptr::null(),
                })
            };
            RM_ROOTS_OK
        }
        /// Solves F(x) = 0 with a difference Jacobian. x holds n start values and
        /// receives the root; fx (may be null) receives n residuals; work has
        /// `work_len` values. Writes out on status 0 only. A non-null detail is always written.
        /// # Safety
        /// Pointers must be valid for their sizes, aligned and free of races; scale
        /// and step hold n values when not null. The callback must not unwind.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $solve(
            f: RmRootsSystemFn<$t>,
            ctx: *mut c_void,
            n: u32,
            x: *mut $t,
            fx: *mut $t,
            options: *const RmRootsSystemOptions<$t>,
            work: *mut $t,
            work_len: u32,
            out: *mut RmRootsSystemResult<$t>,
            detail: *mut RmRootsError<$t>,
        ) -> i32 {
            // SAFETY: the export's caller guarantees the pointer and callback contracts.
            unsafe {
                system_run(&SystemCall {
                    f,
                    jac: None,
                    ctx,
                    n,
                    x,
                    fx,
                    options,
                    work,
                    work_len,
                    out,
                    detail,
                })
            }
        }
        /// Like the function without a Jacobian, with the row-major n*n Jacobian
        /// from `jac` (`out[i*n+j] = dF_i/dx_j`).
        /// # Safety
        /// The contracts of the function without a Jacobian apply to both callbacks.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $jac(
            f: RmRootsSystemFn<$t>,
            jac: RmRootsSystemFn<$t>,
            ctx: *mut c_void,
            n: u32,
            x: *mut $t,
            fx: *mut $t,
            options: *const RmRootsSystemOptions<$t>,
            work: *mut $t,
            work_len: u32,
            out: *mut RmRootsSystemResult<$t>,
            detail: *mut RmRootsError<$t>,
        ) -> i32 {
            if jac.is_none() {
                // SAFETY: detail validity is guaranteed by the caller.
                return unsafe { with_detail(detail, |_| RM_ROOTS_NULL_POINTER) };
            }
            // SAFETY: the export's caller guarantees the pointer and callback contracts.
            unsafe {
                system_run(&SystemCall {
                    f,
                    jac,
                    ctx,
                    n,
                    x,
                    fx,
                    options,
                    work,
                    work_len,
                    out,
                    detail,
                })
            }
        }
    };
}
polynomial_exports!(
    f64,
    rm_roots_quadratic,
    rm_roots_cubic,
    rm_roots_polynomial,
    rm_roots_polynomial_errors
);
polynomial_exports!(
    f32,
    rm_roots_quadratic_f32,
    rm_roots_cubic_f32,
    rm_roots_polynomial_f32,
    rm_roots_polynomial_errors_f32
);
/// Length of the work buffer (in elements) for a polynomial of the given degree.
#[unsafe(no_mangle)]
pub extern "C" fn rm_roots_polynomial_work_len(degree: usize) -> usize {
    ricemath_roots::polynomial::polynomial_roots_work_len(degree)
}
system_exports!(
    f64,
    rm_roots_system_options_default,
    rm_roots_solve_system,
    rm_roots_solve_system_with_jacobian
);
system_exports!(
    f32,
    rm_roots_system_options_default_f32,
    rm_roots_solve_system_f32,
    rm_roots_solve_system_with_jacobian_f32
);
/// The arguments of one system solver export.
struct SystemCall<T: Float> {
    f: RmRootsSystemFn<T>,
    jac: RmRootsSystemFn<T>,
    ctx: *mut c_void,
    n: u32,
    x: *mut T,
    fx: *mut T,
    options: *const RmRootsSystemOptions<T>,
    work: *mut T,
    work_len: u32,
    out: *mut RmRootsSystemResult<T>,
    detail: *mut RmRootsError<T>,
}
// The caller guarantees valid pointers and callable callbacks, as for the exports.
unsafe fn system_run<T: Float>(call: &SystemCall<T>) -> i32 {
    use ricemath_roots::system::{SystemOptions, solve_system, solve_system_with_jacobian};
    let SystemCall {
        f,
        jac,
        ctx,
        n,
        x,
        fx,
        options,
        work,
        work_len,
        out,
        detail,
    } = *call;
    let body = |data: &mut RmRootsError<T>| {
        let Some(f) = f else {
            return RM_ROOTS_NULL_POINTER;
        };
        if x.is_null() || options.is_null() || out.is_null() || work.is_null() {
            return RM_ROOTS_NULL_POINTER;
        }
        if !(1..=RM_ROOTS_MAX_UNKNOWNS).contains(&n) {
            return error_detail(
                data,
                Error::InvalidInput {
                    reason: "n outside 1 to 50",
                },
            );
        }
        let len = n as usize;
        // SAFETY: non-null options points to an initialized, aligned caller value.
        let input = unsafe { *options };
        // SAFETY: scale and step hold n values when not null (caller contract).
        let scale = (!input.scale.is_null())
            .then(|| unsafe { core::slice::from_raw_parts(input.scale, len) });
        // SAFETY: as above.
        let step = (!input.step.is_null())
            .then(|| unsafe { core::slice::from_raw_parts(input.step, len) });
        let mut o = SystemOptions::<T>::default();
        o.f_tol = input.f_tol;
        o.x_tol = input.x_tol;
        o.max_evals = input.max_evals;
        o.scale = scale;
        o.step = step;
        // SAFETY: x holds n values and work holds work_len values (caller contract).
        let xs = unsafe { core::slice::from_raw_parts_mut(x, len) };
        // SAFETY: as above.
        let ws = unsafe { core::slice::from_raw_parts_mut(work, work_len as usize) };
        let call_f = |p: &[T], q: &mut [T]| {
            // SAFETY: the callback contract; p has n values and q has room for n.
            unsafe { f(p.as_ptr(), q.as_mut_ptr(), ctx) != 0 }
        };
        let run = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| match jac {
            Some(g) => solve_system_with_jacobian(
                call_f,
                // SAFETY: the callback contract; q has room for n*n values.
                |p: &[T], q: &mut [T]| unsafe { g(p.as_ptr(), q.as_mut_ptr(), ctx) != 0 },
                xs,
                &o,
                ws,
            ),
            None => solve_system(call_f, xs, &o, ws),
        }));
        match run {
            Ok(Ok(r)) => {
                if !fx.is_null() {
                    // SAFETY: fx holds n values when not null (caller contract).
                    unsafe { core::slice::from_raw_parts_mut(fx, len) }.copy_from_slice(r.f());
                }
                // SAFETY: non-null out is aligned and writable.
                unsafe {
                    out.write(RmRootsSystemResult {
                        residual: r.residual,
                        condition: r.condition,
                        iterations: r.iterations,
                        evaluations: r.evaluations,
                        jacobian_evaluations: r.jacobian_evaluations,
                        stop: system_stop_code(r.stop),
                    });
                }
                RM_ROOTS_OK
            }
            Ok(Err(e)) => error_detail(data, e),
            Err(_) => RM_ROOTS_PANIC,
        }
    };
    // SAFETY: the caller guarantees valid detail storage.
    unsafe { with_detail(detail, body) }
}
/// Returns a static nul-terminated status name.
#[unsafe(no_mangle)]
pub extern "C" fn rm_roots_status_name(status: i32) -> *const c_char {
    match status {
        RM_ROOTS_OK => c"ok",
        RM_ROOTS_NO_SIGN_CHANGE => c"no_sign_change",
        RM_ROOTS_NON_FINITE_VALUE => c"non_finite_value",
        RM_ROOTS_INVALID_INPUT => c"invalid_input",
        RM_ROOTS_ITERATION_LIMIT => c"iteration_limit",
        RM_ROOTS_NULL_POINTER => c"null_pointer",
        RM_ROOTS_PANIC => c"panic",
        RM_ROOTS_UNKNOWN_ERROR => c"unknown_error",
        RM_ROOTS_OVERFLOW => c"overflow",
        _ => c"unknown",
    }
    .as_ptr()
}
const CORE_VERSION: &CStr = c"0.2.0";
/// Returns the static nul-terminated core version.
#[unsafe(no_mangle)]
pub extern "C" fn rm_roots_version() -> *const c_char {
    CORE_VERSION.as_ptr()
}
#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{offset_of, size_of};
    use core::ptr::{null, null_mut};
    macro_rules! bits {
        ($($actual:expr => $expected:expr),+) => {
            $(assert_eq!($actual.to_bits(), $expected.to_bits());)+
        };
    }
    macro_rules! detail_tests {
        ($name:ident, $t:ty; $brent:ident, $bd:ident, $bisect:ident, $newton:ident, $expand:ident,
         $size:expr, [$($offset:expr),+]) => {
            #[test]
            fn $name() {
                fn cubic(x: $t) -> $t { x*x*x - 2.0*x - 5.0 }
                unsafe extern "C" fn f(x: $t, _: *mut c_void) -> $t { cubic(x) }
                unsafe extern "C" fn positive(x: $t, _: *mut c_void) -> $t { x*x + 1.0 }
                unsafe extern "C" fn nan(_: $t, _: *mut c_void) -> $t { <$t>::NAN }
                unsafe extern "C" fn d1(_: $t, _: *mut c_void, _: *mut $t, _: *mut $t) {}
                let mut core = Options::<$t>::default();
                let mut options = RmRootsOptions { xtol: core.xtol, rtol: core.rtol, max_iter: core.max_iter };
                let mut out = RmRootsResult::<$t>::default();
                let mut old = out;
                let mut detail = RmRootsError { status: -1, x: 0.0, value: 0.0, lo: 0.0,
                    hi: 0.0, f_lo: 0.0, f_hi: 0.0, reason: [1; 64] };
                // SAFETY: pointers refer to live, distinct locals; callbacks obey their contracts.
                unsafe {
                    assert_eq!($brent(Some(f), null_mut(), 2.0, 3.0, &options, &mut old), 0);
                    assert_eq!($bd(Some(f), null_mut(), 2.0, 3.0, &options, &mut out, &mut detail), 0);
                    bits!(out.root => old.root, out.value => old.value, out.lo => old.lo, out.hi => old.hi);
                    assert_eq!((out.iterations, out.evaluations, out.stop), (old.iterations, old.evaluations, old.stop));
                    assert_eq!(detail.status, 0);
                    assert!([detail.x, detail.value, detail.lo, detail.hi, detail.f_lo, detail.f_hi].iter().all(|v| v.is_nan()));
                    assert_eq!(detail.reason, [0; 64]);
                    assert_eq!($bisect(Some(positive), null_mut(), -1.0, 1.0, &options, &mut out, &mut detail), 1);
                    let Error::NoSignChange { lo, hi, f_lo, f_hi } = ricemath_roots::bisect(
                        |x: $t| x*x+1.0, -1.0, 1.0, &core).unwrap_err() else { panic!("expected no sign change") };
                    assert_eq!(detail.status, 1);
                    bits!(detail.lo => lo, detail.hi => hi, detail.f_lo => f_lo, detail.f_hi => f_hi);
                    assert_eq!($bisect(Some(nan), null_mut(), -1.0, 1.0, &options, &mut out, &mut detail), 2);
                    let Error::NonFiniteValue { x, .. } = ricemath_roots::bisect(
                        |_: $t| <$t>::NAN, -1.0, 1.0, &core).unwrap_err() else { panic!("expected nonfinite value") };
                    assert_eq!(detail.status, 2);
                    bits!(detail.x => x);
                    assert!(detail.value.is_nan());
                    options.max_iter = 0;
                    assert_eq!($bisect(Some(f), null_mut(), 2.0, 3.0, &options, &mut out, &mut detail), 3);
                    assert_eq!(detail.status, 3);
                    assert_eq!(CStr::from_ptr(detail.reason.as_ptr()).to_str().unwrap(), "max_iter must be at least 1");
                    options.max_iter = core.max_iter;
                    assert_eq!($newton(Some(d1), null_mut(), 2.0, 3.0, 9.0, &options, &mut out, &mut detail), 3);
                    assert_eq!(CStr::from_ptr(detail.reason.as_ptr()).to_str().unwrap(), "x0 must be finite and inside the bracket");
                    let mut bracket = RmRootsBracket::<$t>::default();
                    assert_eq!($expand(Some(f), null_mut(), 2.0, 3.0, 1.0, 10, &mut bracket, &mut detail), 3);
                    assert_eq!(CStr::from_ptr(detail.reason.as_ptr()).to_str().unwrap(), "factor must be finite and greater than one");
                    options.max_iter = 1;
                    core.max_iter = 1;
                    assert_eq!($bisect(Some(f), null_mut(), 2.0, 3.0, &options, &mut out, &mut detail), 4);
                    let Error::IterationLimit { best, bracket, .. } = ricemath_roots::bisect(
                        cubic, 2.0, 3.0, &core).unwrap_err() else { panic!("expected iteration limit") };
                    assert_eq!(detail.status, 4);
                    bits!(detail.x => best, detail.lo => bracket.0, detail.hi => bracket.1);
                    assert!(detail.f_lo.is_nan());
                    assert_eq!($bd(Some(f), null_mut(), 2.0, 3.0, &options, null_mut(), &mut detail), 5);
                    assert_eq!(detail.status, 5);
                    assert!([detail.x, detail.value, detail.lo, detail.hi, detail.f_lo, detail.f_hi].iter().all(|v| v.is_nan()));
                    assert_eq!(detail.reason, [0; 64]);
                    let sentinel = out;
                    assert_eq!(run(Some(f), &options, &mut out, &mut detail, |_, _| panic!("core panic")), 6);
                    assert_eq!(detail.status, 6);
                    assert!(detail.x.is_nan());
                    assert_eq!(detail.reason, [0; 64]);
                    bits!(out.root => sentinel.root, out.lo => sentinel.lo, out.hi => sentinel.hi);
                    options.max_iter = 100;
                    assert_eq!($bd(Some(f), null_mut(), 2.0, 3.0, &options, &mut out, null_mut()),
                        $brent(Some(f), null_mut(), 2.0, 3.0, &options, &mut old));
                    assert_eq!(out, old);
                }
                assert_eq!(size_of::<RmRootsError<$t>>(), $size);
                assert_eq!([offset_of!(RmRootsError<$t>, status), offset_of!(RmRootsError<$t>, x),
                    offset_of!(RmRootsError<$t>, value), offset_of!(RmRootsError<$t>, lo),
                    offset_of!(RmRootsError<$t>, hi), offset_of!(RmRootsError<$t>, f_lo),
                    offset_of!(RmRootsError<$t>, f_hi), offset_of!(RmRootsError<$t>, reason)], [$($offset),+]);
            }
        };
    }
    detail_tests!(detail_f64, f64; rm_roots_brent, rm_roots_brent_detail, rm_roots_bisect_detail,
        rm_roots_newton_detail, rm_roots_expand_bracket_detail, 120, [0, 8, 16, 24, 32, 40, 48, 56]);
    detail_tests!(detail_f32, f32; rm_roots_brent_f32, rm_roots_brent_detail_f32, rm_roots_bisect_detail_f32,
        rm_roots_newton_detail_f32, rm_roots_expand_bracket_detail_f32, 92, [0, 4, 8, 12, 16, 20, 24, 28]);
    #[test]
    fn reason_is_truncated_and_terminated() {
        let bytes = reason_bytes(core::str::from_utf8(&[b'a'; 100]).unwrap());
        assert_eq!(
            bytes.get(..63).unwrap(),
            &[c_char::from_ne_bytes(*b"a"); 63]
        );
        assert_eq!(bytes.get(63), Some(&0));
    }
    macro_rules! precision_tests {
        ($name:ident, $panic_name:ident, $t:ty, $bisect:ident, $defaults:ident) => {
            #[test]
            fn $name() {
                unsafe extern "C" fn cubic(x: $t, ctx: *mut c_void) -> $t {
                    // SAFETY: tests pass a live, exclusively accessed u32 counter.
                    unsafe { *ctx.cast::<u32>() += 1 };
                    x * x * x - 2.0 * x - 5.0
                }
                unsafe extern "C" fn positive(x: $t, _: *mut c_void) -> $t {
                    x * x + 1.0
                }
                unsafe extern "C" fn nan(_: $t, _: *mut c_void) -> $t {
                    <$t>::NAN
                }
                let mut count = 0u32;
                let ctx = (&raw mut count).cast();
                let mut options = RmRootsOptions::<$t>::default();
                let mut out = RmRootsResult::<$t>::default();
                let core = Options::<$t>::default();
                // SAFETY: all non-null pointers refer to live aligned local values;
                // callbacks obey their contracts and ctx points to count.
                unsafe {
                    assert_eq!($defaults(null_mut()), RM_ROOTS_NULL_POINTER);
                    assert_eq!($defaults(&mut options), RM_ROOTS_OK);
                    assert_eq!(
                        (options.xtol, options.rtol, options.max_iter),
                        (core.xtol, core.rtol, core.max_iter)
                    );
                    macro_rules! check {
                        ($status:expr, $f:expr, $o:expr, $out:expr) => {
                            assert_eq!($bisect($f, ctx, 2.0, 3.0, $o, $out), $status);
                        };
                    }
                    check!(RM_ROOTS_OK, Some(cubic), &options, &mut out);
                    let expected =
                        ricemath_roots::bisect(|x: $t| x * x * x - 2.0 * x - 5.0, 2.0, 3.0, &core)
                            .unwrap();
                    bits!(out.root => expected.root, out.value => expected.value,
                        out.lo => expected.bracket.0, out.hi => expected.bracket.1);
                    assert_eq!(out.iterations, expected.iterations);
                    assert_eq!(out.evaluations, expected.evaluations);
                    assert_eq!(out.stop, RM_ROOTS_STOP_TOLERANCE);
                    assert_eq!(count, out.evaluations);
                    count = 0;
                    let sentinel = out;
                    check!(RM_ROOTS_NULL_POINTER, None, &options, &mut out);
                    check!(RM_ROOTS_NULL_POINTER, Some(cubic), null(), &mut out);
                    check!(RM_ROOTS_NULL_POINTER, Some(cubic), &options, null_mut());
                    assert_eq!(count, 0);
                    assert_eq!(out, sentinel);
                    assert_eq!(
                        $bisect(Some(positive), null_mut(), -1.0, 1.0, &options, &mut out),
                        RM_ROOTS_NO_SIGN_CHANGE
                    );
                    assert_eq!(out, sentinel);
                    assert_eq!(
                        $bisect(Some(nan), null_mut(), -1.0, 1.0, &options, &mut out),
                        RM_ROOTS_NON_FINITE_VALUE
                    );
                    assert_eq!(out, sentinel);
                    options.max_iter = 0;
                    check!(RM_ROOTS_INVALID_INPUT, Some(cubic), &options, &mut out);
                    assert_eq!(count, 0);
                    assert_eq!(out, sentinel);
                    options.max_iter = 1;
                    check!(RM_ROOTS_ITERATION_LIMIT, Some(cubic), &options, &mut out);
                    let mut limited = core;
                    limited.max_iter = 1;
                    let error = ricemath_roots::bisect(
                        |x: $t| x*x*x-2.0*x-5.0, 2.0, 3.0, &limited).unwrap_err();
                    let Error::IterationLimit { best, bracket, iterations, evaluations } = error
                    else { panic!("expected iteration limit") };
                    assert_eq!(
                        [out.root.to_bits(), out.lo.to_bits(), out.hi.to_bits()],
                        [best.to_bits(), bracket.0.to_bits(), bracket.1.to_bits()]
                    );
                    assert_eq!(
                        (out.iterations, out.evaluations, out.stop),
                        (iterations, evaluations, RM_ROOTS_STOP_NONE)
                    );
                    assert!(out.value.is_nan());
                    assert_eq!(count, evaluations);
                }
            }
            #[test]
            fn $panic_name() {
                unsafe extern "C" fn value(x: $t, _: *mut c_void) -> $t {
                    x
                }
                let mut options = RmRootsOptions::<$t>::default();
                let mut out = RmRootsResult::<$t>::default();
                let sentinel = out;
                // SAFETY: all pointers refer to live aligned locals; the callback is never called.
                let defaults = unsafe { $defaults(&mut options) };
                assert_eq!(defaults, RM_ROOTS_OK);
                // SAFETY: as above; run catches the panic of the solver closure.
                let status = unsafe {
                    run(Some(value), &options, &mut out, null_mut(), |_, _| panic!("core panic"))
                };
                assert_eq!(status, RM_ROOTS_PANIC);
                assert_eq!(out, sentinel);
            }
        };
    }
    precision_tests!(
        f64_boundary,
        f64_core_panic,
        f64,
        rm_roots_bisect,
        rm_roots_options_default
    );
    precision_tests!(
        f32_boundary,
        f32_core_panic,
        f32,
        rm_roots_bisect_f32,
        rm_roots_options_default_f32
    );
    macro_rules! all_solver_tests {
        ($name:ident, $t:ty, [$($export:ident => $solver:ident),+],
         $newton:ident, $halley:ident, $expand:ident) => {
            #[test]
            fn $name() {
                fn cubic(x: $t) -> $t { x * x * x - 2.0 * x - 5.0 }
                unsafe extern "C" fn value(x: $t, _: *mut c_void) -> $t { cubic(x) }
                unsafe extern "C" fn linear(x: $t, _: *mut c_void) -> $t { x - 10.0 }
                unsafe extern "C" fn d1(x: $t, _: *mut c_void, v: *mut $t, d: *mut $t) {
                    // SAFETY: the wrapper supplies writable local outputs.
                    unsafe { *v = cubic(x); *d = 3.0 * x * x - 2.0; }
                }
                unsafe extern "C" fn d2(x: $t, ctx: *mut c_void,
                    v: *mut $t, d: *mut $t, dd: *mut $t) {
                    // SAFETY: the wrapper supplies writable local outputs.
                    unsafe { d1(x, ctx, v, d); *dd = 6.0 * x; }
                }
                unsafe extern "C" fn empty(_: $t, _: *mut c_void, _: *mut $t, _: *mut $t) {}
                unsafe extern "C" fn value_only(x: $t, _: *mut c_void,
                    v: *mut $t, _: *mut $t) {
                    // SAFETY: the wrapper supplies a writable local value.
                    unsafe { *v = cubic(x); }
                }
                let core = Options::<$t>::default();
                let options = RmRootsOptions { xtol: core.xtol, rtol: core.rtol,
                    max_iter: core.max_iter };
                let mut out = RmRootsResult::<$t>::default();
                let check = |out: RmRootsResult<$t>, expected: Root<$t>| {
                    bits!(out.root => expected.root, out.value => expected.value,
                        out.lo => expected.bracket.0, out.hi => expected.bracket.1);
                    assert_eq!((out.iterations, out.evaluations, out.stop),
                        (expected.iterations, expected.evaluations, stop_code(expected.stop)));
                };
                // SAFETY: all pointers refer to live locals and callbacks obey their contracts.
                unsafe {
                    let solvers: &[(unsafe extern "C" fn(RmRootsFn<$t>, *mut c_void,
                        $t, $t, *const RmRootsOptions<$t>, *mut RmRootsResult<$t>) -> i32,
                        Root<$t>)] = &[$(($export,
                            ricemath_roots::$solver(cubic, 2.0, 3.0, &core).unwrap())),+];
                    for &(export, expected) in solvers {
                        assert_eq!(export(Some(value), null_mut(), 2.0, 3.0,
                            &options, &mut out), RM_ROOTS_OK);
                        check(out, expected);
                        assert_eq!(export(None, null_mut(), 2.0, 3.0,
                            &options, &mut out), RM_ROOTS_NULL_POINTER);
                    }
                    macro_rules! derivative_check {
                        ($api:ident, $callback:ident, $expected:expr) => {
                            assert_eq!($api(Some($callback), null_mut(), 2.0, 3.0,
                                2.5, &options, &mut out), RM_ROOTS_OK);
                            check(out, $expected);
                            let sentinel = out;
                            assert_eq!($api(None, null_mut(), 2.0, 3.0, 2.5,
                                &options, &mut out), RM_ROOTS_NULL_POINTER);
                            assert_eq!($api(Some($callback), null_mut(), 2.0, 3.0,
                                2.5, null(), &mut out), RM_ROOTS_NULL_POINTER);
                            assert_eq!($api(Some($callback), null_mut(), 2.0, 3.0,
                                2.5, &options, null_mut()), RM_ROOTS_NULL_POINTER);
                            assert_eq!(out, sentinel);
                        };
                    }
                    derivative_check!($newton, d1, ricemath_roots::newton(
                        |x| (cubic(x), 3.0*x*x-2.0), 2.0, 3.0, 2.5, &core).unwrap());
                    derivative_check!($halley, d2, ricemath_roots::halley(
                        |x| (cubic(x), 3.0*x*x-2.0, 6.0*x), 2.0, 3.0, 2.5, &core).unwrap());
                    derivative_check!($newton, value_only, ricemath_roots::newton(
                        |x| (cubic(x), <$t>::NAN), 2.0, 3.0, 2.5, &core).unwrap());
                    let sentinel = out;
                    assert_eq!($newton(Some(empty), null_mut(), 2.0, 3.0, 2.5,
                        &options, &mut out), RM_ROOTS_NON_FINITE_VALUE);
                    assert_eq!(out, sentinel);
                    let mut bracket = RmRootsBracket::<$t>::default();
                    assert_eq!($expand(Some(linear), null_mut(), 0.0, 1.0, 2.0, 10,
                        &mut bracket), RM_ROOTS_OK);
                    let expected = ricemath_roots::expand_bracket(
                        |x: $t| x - 10.0, 0.0, 1.0, 2.0, 10).unwrap();
                    bits!(bracket.lo => expected.lo, bracket.hi => expected.hi,
                        bracket.f_lo => expected.f_lo, bracket.f_hi => expected.f_hi);
                    assert_eq!(bracket.evaluations, expected.evaluations);
                    let sentinel = bracket;
                    assert_eq!($expand(Some(linear), null_mut(), 0.0, 1.0, 1.0, 10,
                        &mut bracket), RM_ROOTS_INVALID_INPUT);
                    assert_eq!($expand(None, null_mut(), 0.0, 1.0, 2.0, 10,
                        &mut bracket), RM_ROOTS_NULL_POINTER);
                    assert_eq!($expand(Some(linear), null_mut(), 0.0, 1.0, 2.0, 10,
                        null_mut()), RM_ROOTS_NULL_POINTER);
                    assert_eq!(bracket, sentinel);
                }
            }
        };
    }
    all_solver_tests!(all_f64, f64, [rm_roots_brent => brent,
        rm_roots_toms748 => toms748, rm_roots_chandrupatla => chandrupatla,
        rm_roots_itp => itp, rm_roots_ridders => ridders],
        rm_roots_newton, rm_roots_halley, rm_roots_expand_bracket);
    all_solver_tests!(all_f32, f32, [rm_roots_brent_f32 => brent,
        rm_roots_toms748_f32 => toms748, rm_roots_chandrupatla_f32 => chandrupatla,
        rm_roots_itp_f32 => itp, rm_roots_ridders_f32 => ridders],
        rm_roots_newton_f32, rm_roots_halley_f32, rm_roots_expand_bracket_f32);
    #[test]
    fn names_and_version() {
        let names = "ok,no_sign_change,non_finite_value,invalid_input,iteration_limit,null_pointer,panic,unknown_error";
        for (code, name) in names.split(',').enumerate() {
            let status = rm_roots_status_name(i32::try_from(code).unwrap());
            // SAFETY: status_name returns a static nul-terminated string.
            let text = unsafe { CStr::from_ptr(status) };
            assert_eq!(text.to_str().unwrap(), name);
        }
        // SAFETY: status_name returns a static nul-terminated string.
        let unknown = unsafe { CStr::from_ptr(rm_roots_status_name(99)) };
        assert_eq!(unknown, c"unknown");
        // SAFETY: the version is a static nul-terminated string.
        let version = unsafe { CStr::from_ptr(rm_roots_version()) };
        assert_eq!(version.to_str().unwrap(), ricemath_roots::VERSION);
        assert_eq!(stop_code(Stop::ExactZero), RM_ROOTS_STOP_EXACT_ZERO);
        assert_eq!(stop_code(Stop::NoProgress), RM_ROOTS_STOP_NO_PROGRESS);
    }
    #[test]
    fn layouts() {
        macro_rules! layout {
            ($s:ty, $size:expr, $($field:ident: $offset:expr),+) => {
                assert_eq!(
                    (size_of::<$s>(), [$(offset_of!($s, $field)),+]),
                    ($size, [$($offset),+])
                );
            };
        }
        layout!(RmRootsOptions<f64>, 24, xtol: 0, rtol: 8, max_iter: 16);
        layout!(RmRootsOptions<f32>, 12, xtol: 0, rtol: 4, max_iter: 8);
        layout!(RmRootsResult<f64>, 48, root: 0, value: 8, lo: 16, hi: 24, iterations: 32, evaluations: 36, stop: 40);
        layout!(RmRootsResult<f32>, 28, root: 0, value: 4, lo: 8, hi: 12, iterations: 16, evaluations: 20, stop: 24);
        layout!(RmRootsBracket<f64>, 40, lo: 0, hi: 8, f_lo: 16, f_hi: 24, evaluations: 32);
        layout!(RmRootsBracket<f32>, 20, lo: 0, hi: 4, f_lo: 8, f_hi: 12, evaluations: 16);
    }
}
