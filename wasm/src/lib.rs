//! Plain C ABI WebAssembly module with the single host import `env.rm_roots_host`.
//!
//! One instance is for one thread; native callers must also serialize access.
//! A callback may call the module again: exports use local results and copy them
//! to shared buffers only at the end. Copy a result before the next successful call.
//! A Rust panic in WebAssembly stops the instance with a trap; capi's `catch_unwind`
//! catches nothing there. JavaScript receives a `WebAssembly.RuntimeError`.
#[cfg(not(target_arch = "wasm32"))]
use core::cell::Cell;
use core::{cell::UnsafeCell, ffi::c_void};
use ricemath_roots::Scalar;
use ricemath_roots_capi::{
    RM_ROOTS_ITERATION_LIMIT, RM_ROOTS_OK, RmRootsBracket, RmRootsOptions, RmRootsResult,
    RmRootsSystemOptions, RmRootsSystemResult, rm_roots_bisect, rm_roots_bisect_f32,
    rm_roots_brent, rm_roots_brent_f32, rm_roots_chandrupatla, rm_roots_chandrupatla_f32,
    rm_roots_cubic, rm_roots_expand_bracket, rm_roots_expand_bracket_f32, rm_roots_halley,
    rm_roots_halley_f32, rm_roots_itp, rm_roots_itp_f32, rm_roots_newton, rm_roots_newton_f32,
    rm_roots_polynomial, rm_roots_polynomial_errors, rm_roots_polynomial_work_len,
    rm_roots_quadratic, rm_roots_ridders, rm_roots_ridders_f32, rm_roots_solve_system,
    rm_roots_solve_system_with_jacobian, rm_roots_status_name, rm_roots_system_options_default,
    rm_roots_system_work_len, rm_roots_toms748, rm_roots_toms748_f32, rm_roots_version,
};

#[cfg(feature = "catalog")]
#[path = "../../tests/common/mod.rs"]
mod common;
// The shared test module also holds the replay helpers of the solver tests. These references
// keep the items that this module does not call live, so no lint exception is needed. They
// are compile-time only.
#[cfg(feature = "catalog")]
const _: () = {
    use common::replay::{Case, Probe, Report, bisection_bound, replay};
    use ricemath_roots::{Error, Options, Root};

    type Solver = for<'a, 'b, 'c, 'd> fn(
        &'a Case<'b, f64>,
        &'c Probe<'d, f64>,
        &Options<f64>,
    ) -> Option<Result<Root<f64>, Error<f64>>>;
    type Bound = for<'a, 'b> fn(&'a Case<'b, f64>) -> u32;

    let _: fn(Solver, Bound) -> Report = replay::<f64, Solver, Bound>;
    let _: Bound = bisection_bound::<f64>;
    let _: fn(common::Family) -> bool = common::Family::has_derivatives;
    let _: for<'a, 'b> fn(&'a Case<'b, f64>) -> Option<f64> = |c| c.x0;
    let _: for<'a, 'b> fn(&'a Probe<'b, f64>, f64) -> f64 = |p, x| p.f(x);
    let _: for<'a, 'b> fn(&'a Probe<'b, f64>, f64) -> (f64, f64) = |p, x| p.d1(x);
    let _: for<'a, 'b> fn(&'a Probe<'b, f64>, f64) -> (f64, f64, f64) = |p, x| p.d2(x);
    let _: for<'a, 'b> fn(&'a Probe<'b, f64>) -> u32 = |p| p.calls();
    let _: fn(&Report) -> (usize, usize, u64, u32) =
        |r| (r.rows, r.skipped, r.evaluations, r.max_evaluations.0);
};
#[cfg(feature = "catalog")]
static CATALOG: std::sync::OnceLock<Vec<common::Problem>> = std::sync::OnceLock::new();
#[cfg(feature = "catalog")]
struct CatalogOutput(UnsafeCell<[f64; 3]>);
#[cfg(feature = "catalog")]
// SAFETY: the instance is single threaded; native callers must serialize access.
unsafe impl Sync for CatalogOutput {}
#[cfg(feature = "catalog")]
static CATALOG_OUTPUT: CatalogOutput = CatalogOutput(UnsafeCell::new([f64::NAN; 3]));
#[cfg(feature = "catalog")]
fn catalog() -> &'static [common::Problem] {
    CATALOG.get_or_init(common::catalog)
}
/// Returns the number of problems in the optional catalog.
#[cfg(feature = "catalog")]
#[unsafe(no_mangle)]
pub extern "C" fn rm_roots_wasm_catalog_len() -> u32 {
    addr32(catalog().len())
}
/// Returns the address of three f64 catalog outputs: value, d1, d2.
#[cfg(feature = "catalog")]
#[unsafe(no_mangle)]
pub extern "C" fn rm_roots_wasm_catalog_out_ptr() -> u32 {
    addr32(CATALOG_OUTPUT.0.get() as usize)
}
/// Evaluates a catalog problem, or writes three NaNs and returns 1 for an invalid index.
#[cfg(feature = "catalog")]
#[unsafe(no_mangle)]
pub extern "C" fn rm_roots_wasm_catalog_eval(index: u32, x: f64) -> i32 {
    let problem = catalog().get(index as usize);
    let out = problem.map_or([f64::NAN; 3], |p| {
        [
            p.f(x),
            p.d1(x).unwrap_or(f64::NAN),
            p.d2(x).unwrap_or(f64::NAN),
        ]
    });
    // SAFETY: single-thread access; no references to the output span a callback.
    unsafe { CATALOG_OUTPUT.0.get().write(out) };
    i32::from(problem.is_none())
}

/// Status for a method outside 0 through 7; no callback is invoked.
pub const RM_ROOTS_WASM_UNKNOWN_METHOD: i32 = 100;
/// Status for a polynomial that has fewer than 2 or more than 129 coefficients.
pub const RM_ROOTS_WASM_INVALID_INPUT: i32 = 3;
#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn rm_roots_host(handle: u32, x: f64, out: *mut f64);
}
#[cfg(not(target_arch = "wasm32"))]
type NativeHost = fn(u32, f64, &mut [f64; 3]);
#[cfg(not(target_arch = "wasm32"))]
std::thread_local! {
    static NATIVE_HOST: Cell<Option<NativeHost>> = const { Cell::new(None) };
}
fn host_call(handle: u32, x: f64) -> [f64; 3] {
    let mut out = [f64::NAN; 3];
    #[cfg(target_arch = "wasm32")]
    // SAFETY: the host may write only these three live, aligned f64 values.
    unsafe {
        rm_roots_host(handle, x, out.as_mut_ptr())
    };
    #[cfg(not(target_arch = "wasm32"))]
    NATIVE_HOST.with(|host| {
        if let Some(f) = host.get() {
            f(handle, x, &mut out);
        }
    });
    out
}
/// Address as a 32-bit WebAssembly pointer; keeps the low 32 bits (all of them on wasm32).
fn addr32(address: usize) -> u32 {
    u32::try_from(address & 0xFFFF_FFFF).unwrap_or(0)
}
macro_rules! callbacks {
    ($t:ty, $value:ident, $d1:ident, $d2:ident) => {
        unsafe extern "C" fn $value(x: $t, ctx: *mut c_void) -> $t {
            <$t as Scalar>::from_f64(host_call(addr32(ctx.addr()), f64::from(x))[0])
        }
        unsafe extern "C" fn $d1(x: $t, ctx: *mut c_void, value: *mut $t, d1: *mut $t) {
            let out = host_call(addr32(ctx.addr()), f64::from(x));
            // SAFETY: capi supplies distinct writable locals, valid through the host call.
            unsafe {
                value.write(<$t as Scalar>::from_f64(out[0]));
                d1.write(<$t as Scalar>::from_f64(out[1]));
            }
        }
        unsafe extern "C" fn $d2(
            x: $t,
            ctx: *mut c_void,
            value: *mut $t,
            d1: *mut $t,
            d2: *mut $t,
        ) {
            let out = host_call(addr32(ctx.addr()), f64::from(x));
            // SAFETY: capi supplies distinct writable locals, valid through the host call.
            unsafe {
                value.write(<$t as Scalar>::from_f64(out[0]));
                d1.write(<$t as Scalar>::from_f64(out[1]));
                d2.write(<$t as Scalar>::from_f64(out[2]));
            }
        }
    };
}
callbacks!(f64, value_f64, d1_f64, d2_f64);
callbacks!(f32, value_f32, d1_f32, d2_f32);
type Storage = (
    RmRootsResult<f64>,
    RmRootsResult<f32>,
    RmRootsBracket<f64>,
    RmRootsBracket<f32>,
);
struct Buffers(UnsafeCell<Storage>);
// SAFETY: each instance has one thread; native callers must serialize all access.
unsafe impl Sync for Buffers {}
// SAFETY: all four repr(C) buffer types contain only floats and integers;
// zero is a valid initial value for every field, including stop (NONE).
static BUFFERS: Buffers = Buffers(UnsafeCell::new(unsafe { core::mem::zeroed() }));
macro_rules! exports {
    ($t:ty, $solve:ident, $expand:ident, $result_ptr:ident, $bracket_ptr:ident,
     $xtol:ident, $rtol:ident, $max_iter:ident, $defaults:ident, $r:tt, $b:tt,
     $value:ident, $d1:ident, $d2:ident, $exp:ident; $($method:literal => $solver:ident),+;
     $newton:ident, $halley:ident) => {
        /// Solves using method 0..7 (bisect, Brent, TOMS748, Chandrupatla, ITP, Ridders, Newton, Halley).
        /// Stores a result only for status 0 or 4. Only Newton and Halley use x0.
        #[unsafe(no_mangle)]
        pub extern "C" fn $solve(method: u32, handle: u32, a: $t, b: $t, x0: $t,
            xtol: $t, rtol: $t, max_iter: u32) -> i32 {
            let options = RmRootsOptions { xtol, rtol, max_iter };
            let mut result = RmRootsResult::default();
            let ctx = core::ptr::without_provenance_mut::<c_void>(handle as usize);
            // SAFETY: options and output are aligned locals. Trampolines obey capi's
            // contract; ctx encodes an integer and is never dereferenced.
            let status = unsafe { match method {
                $($method => $solver(Some($value), ctx, a, b, &options, &mut result),)+
                6 => $newton(Some($d1), ctx, a, b, x0, &options, &mut result),
                7 => $halley(Some($d2), ctx, a, b, x0, &options, &mut result),
                _ => return RM_ROOTS_WASM_UNKNOWN_METHOD,
            } };
            if status == RM_ROOTS_OK || status == RM_ROOTS_ITERATION_LIMIT {
                // SAFETY: single-thread access; no buffer reference spans a callback.
                unsafe { core::ptr::addr_of_mut!((*BUFFERS.0.get()).$r).write(result) };
            }
            status
        }
        /// Expands a bracket, storing it only on status 0.
        #[unsafe(no_mangle)]
        pub extern "C" fn $expand(handle: u32, a: $t, b: $t, factor: $t, max_steps: u32) -> i32 {
            let mut bracket = RmRootsBracket::default();
            let ctx = core::ptr::without_provenance_mut::<c_void>(handle as usize);
            // SAFETY: the trampoline accepts ctx, and output is a writable aligned local.
            let status = unsafe { $exp(Some($value), ctx, a, b, factor, max_steps, &mut bracket) };
            if status == RM_ROOTS_OK {
                // SAFETY: single-thread access; no buffer reference spans a callback.
                unsafe { core::ptr::addr_of_mut!((*BUFFERS.0.get()).$b).write(bracket) };
            }
            status
        }
        /// Returns the address of the result buffer in WebAssembly linear memory.
        #[unsafe(no_mangle)]
        pub extern "C" fn $result_ptr() -> u32 {
            // SAFETY: the static lives for the instance lifetime; only an address is formed.
            unsafe { addr32(core::ptr::addr_of!((*BUFFERS.0.get()).$r) as usize) }
        }
        /// Returns the address of the bracket buffer in WebAssembly linear memory.
        #[unsafe(no_mangle)]
        pub extern "C" fn $bracket_ptr() -> u32 {
            // SAFETY: the static lives for the instance lifetime; only an address is formed.
            unsafe { addr32(core::ptr::addr_of!((*BUFFERS.0.get()).$b) as usize) }
        }
        fn $defaults() -> RmRootsOptions<$t> {
            let mut options = RmRootsOptions::default();
            // SAFETY: options is an aligned, writable local.
            unsafe { ricemath_roots_capi::$defaults(&mut options) };
            options
        }
        /// Returns the C API default absolute tolerance.
        #[unsafe(no_mangle)]
        pub extern "C" fn $xtol() -> $t { $defaults().xtol }
        /// Returns the C API default relative tolerance.
        #[unsafe(no_mangle)]
        pub extern "C" fn $rtol() -> $t { $defaults().rtol }
        /// Returns the C API default iteration limit.
        #[unsafe(no_mangle)]
        pub extern "C" fn $max_iter() -> u32 { $defaults().max_iter }
    };
}
exports!(f64, rm_roots_wasm_solve, rm_roots_wasm_expand, rm_roots_wasm_result_ptr,
    rm_roots_wasm_bracket_ptr, rm_roots_wasm_default_xtol, rm_roots_wasm_default_rtol,
    rm_roots_wasm_default_max_iter, rm_roots_options_default, 0, 2, value_f64, d1_f64, d2_f64,
    rm_roots_expand_bracket; 0 => rm_roots_bisect, 1 => rm_roots_brent, 2 => rm_roots_toms748,
    3 => rm_roots_chandrupatla, 4 => rm_roots_itp, 5 => rm_roots_ridders; rm_roots_newton, rm_roots_halley);
exports!(f32, rm_roots_wasm_solve_f32, rm_roots_wasm_expand_f32, rm_roots_wasm_result_ptr_f32,
    rm_roots_wasm_bracket_ptr_f32, rm_roots_wasm_default_xtol_f32, rm_roots_wasm_default_rtol_f32,
    rm_roots_wasm_default_max_iter_f32, rm_roots_options_default_f32, 1, 3, value_f32, d1_f32, d2_f32,
    rm_roots_expand_bracket_f32; 0 => rm_roots_bisect_f32, 1 => rm_roots_brent_f32, 2 => rm_roots_toms748_f32,
    3 => rm_roots_chandrupatla_f32, 4 => rm_roots_itp_f32, 5 => rm_roots_ridders_f32; rm_roots_newton_f32, rm_roots_halley_f32);
// Systems of equations. The host callback is the same import as for one unknown: it gets the
// handle and the kind (0 residual, 1 Jacobian) in `x`, reads the point from the `x_in` buffer,
// writes the values into the `out` buffer and sets slot 0 of its answer to 1 (allowed) or 0
// (point refused). A throw in the host callback is held by the host and ends in a refused point,
// so no exception crosses the C call. One system solve at a time: a callback must not start
// another system solve.
const SYS_MAX: usize = 50;
#[repr(C)]
struct SystemBuffers {
    n: usize,
    x: [f64; SYS_MAX],
    fx: [f64; SYS_MAX],
    scale: [f64; SYS_MAX],
    step: [f64; SYS_MAX],
    x_in: [f64; SYS_MAX],
    out: [f64; SYS_MAX * SYS_MAX],
    work: [f64; 2 * SYS_MAX * SYS_MAX + 11 * SYS_MAX],
    result: RmRootsSystemResult<f64>,
}
struct SystemStorage(UnsafeCell<SystemBuffers>);
// SAFETY: each instance has one thread; native callers must serialize all access.
unsafe impl Sync for SystemStorage {}
// SAFETY: the buffers hold only floats and integers; zero is valid for every field.
static SYSTEM: SystemStorage = SystemStorage(UnsafeCell::new(unsafe { core::mem::zeroed() }));
macro_rules! system_field {
    ($field:ident) => {
        // SAFETY: only an address is formed; the static lives for the whole run.
        addr32(unsafe { core::ptr::addr_of!((*SYSTEM.0.get()).$field) } as usize)
    };
}
/// Returns the address of a system buffer: 0 x, 1 fx, 2 scale, 3 step, 4 `x_in`, 5 out, 6 result.
/// The result holds residual and condition (f64), then `iterations`, `evaluations`,
/// `jacobian_evaluations` (u32) and stop (i32). An unknown index gives 0.
#[unsafe(no_mangle)]
pub extern "C" fn rm_roots_wasm_system_ptr(which: u32) -> u32 {
    match which {
        0 => system_field!(x),
        1 => system_field!(fx),
        2 => system_field!(scale),
        3 => system_field!(step),
        4 => system_field!(x_in),
        5 => system_field!(out),
        6 => system_field!(result),
        _ => 0,
    }
}
/// Returns `2 n^2 + 11 n`, or 0 for n outside 1 to 50.
#[unsafe(no_mangle)]
pub extern "C" fn rm_roots_wasm_system_work_len(n: u32) -> u32 {
    rm_roots_system_work_len(n)
}
fn system_defaults() -> RmRootsSystemOptions<f64> {
    let mut o = RmRootsSystemOptions {
        f_tol: 0.0,
        x_tol: 0.0,
        max_evals: 0,
        scale: core::ptr::null(),
        step: core::ptr::null(),
    };
    // SAFETY: `o` is a live, aligned, writable options value.
    unsafe { rm_roots_system_options_default(&raw mut o) };
    o
}
/// Returns the default `f_tol` of the system solvers.
#[unsafe(no_mangle)]
pub extern "C" fn rm_roots_wasm_system_default_f_tol() -> f64 {
    system_defaults().f_tol
}
/// Returns the default `x_tol` of the system solvers.
#[unsafe(no_mangle)]
pub extern "C" fn rm_roots_wasm_system_default_x_tol() -> f64 {
    system_defaults().x_tol
}
/// Returns the default call limit of the system solvers.
#[unsafe(no_mangle)]
pub extern "C" fn rm_roots_wasm_system_default_max_evals() -> u32 {
    system_defaults().max_evals
}
/// Raw pointer to a float array field of the system buffers.
macro_rules! system_ptr {
    ($field:ident) => {
        // SAFETY: only an address is formed; the static lives for the whole run.
        unsafe { core::ptr::addr_of_mut!((*SYSTEM.0.get()).$field) }.cast::<f64>()
    };
}
/// Copies `len` floats; the two ranges are distinct buffers.
fn copy_floats(from: *const f64, to: *mut f64, len: usize) {
    // SAFETY: the callers pass buffers of at least `len` floats that do not overlap, and no
    // reference to them is live.
    unsafe { core::ptr::copy_nonoverlapping(from, to, len) };
}
fn system_count_ptr() -> *mut usize {
    // SAFETY: only an address is formed; the static lives for the whole run.
    unsafe { core::ptr::addr_of_mut!((*SYSTEM.0.get()).n) }
}
fn system_count() -> usize {
    // SAFETY: the pointer is to the live static; no reference spans a host call.
    unsafe { system_count_ptr().read() }
}
/// Calls the host for kind 0 (residual) or 1 (Jacobian); copies the answer to `out`.
fn system_host(kind: f64, x: *const f64, out: *mut f64, ctx: *mut c_void) -> i32 {
    let n = system_count();
    let len = if kind.to_bits() == 1.0_f64.to_bits() {
        n * n
    } else {
        n
    };
    copy_floats(x, system_ptr!(x_in), n);
    let answer = host_call(addr32(ctx.addr()), kind);
    if answer[0].to_bits() != 1.0_f64.to_bits() {
        return 0;
    }
    copy_floats(system_ptr!(out), out, len);
    1
}
unsafe extern "C" fn system_f(x: *const f64, out: *mut f64, ctx: *mut c_void) -> i32 {
    system_host(0.0, x, out, ctx)
}
unsafe extern "C" fn system_jac(x: *const f64, out: *mut f64, ctx: *mut c_void) -> i32 {
    system_host(1.0, x, out, ctx)
}
/// Solves a system of `n` equations. The `x` buffer holds the start and receives the root, `fx`
/// the residual. `jacobian` 1 uses the Jacobian of the host. `use_scale` and `use_step` 1 read
/// the `scale` and `step` buffers. Returns the C status; the result buffer is written on status 0.
#[unsafe(no_mangle)]
pub extern "C" fn rm_roots_wasm_system_solve(
    jacobian: u32,
    handle: u32,
    n: u32,
    f_tol: f64,
    x_tol: f64,
    max_evals: u32,
    use_scale: u32,
    use_step: u32,
) -> i32 {
    // SAFETY: single-thread access; the count is written before the solver runs.
    unsafe { system_count_ptr().write((n as usize).min(SYS_MAX)) };
    let options = RmRootsSystemOptions {
        f_tol,
        x_tol,
        max_evals,
        scale: if use_scale == 1 {
            system_ptr!(scale).cast_const()
        } else {
            core::ptr::null()
        },
        step: if use_step == 1 {
            system_ptr!(step).cast_const()
        } else {
            core::ptr::null()
        },
    };
    let mut result = RmRootsSystemResult::<f64>::default();
    let ctx = handle as usize as *mut c_void;
    let work_len = rm_roots_system_work_len(n);
    let (x, fx, work) = (system_ptr!(x), system_ptr!(fx), system_ptr!(work));
    let status = if jacobian == 1 {
        // SAFETY: the buffers are live statics that hold the 2 n^2 + 11 n values for n <= 50 (a
        // larger n gives work_len 0 and is refused); the callbacks do not unwind.
        unsafe {
            rm_roots_solve_system_with_jacobian(
                Some(system_f),
                Some(system_jac),
                ctx,
                n,
                x,
                fx,
                &raw const options,
                work,
                work_len,
                &raw mut result,
                core::ptr::null_mut(),
            )
        }
    } else {
        // SAFETY: as above.
        unsafe {
            rm_roots_solve_system(
                Some(system_f),
                ctx,
                n,
                x,
                fx,
                &raw const options,
                work,
                work_len,
                &raw mut result,
                core::ptr::null_mut(),
            )
        }
    };
    if status == RM_ROOTS_OK {
        // SAFETY: only an address is formed; the static lives for the whole run.
        let slot = unsafe { core::ptr::addr_of_mut!((*SYSTEM.0.get()).result) };
        // SAFETY: single-thread access; the result is copied after the solve has ended.
        unsafe { slot.write(result) };
    }
    status
}
/// Returns the address of a static nul-terminated status name.
#[unsafe(no_mangle)]
pub extern "C" fn rm_roots_wasm_status_name(status: i32) -> u32 {
    let ptr = if status == RM_ROOTS_WASM_UNKNOWN_METHOD {
        c"unknown_method".as_ptr()
    } else {
        rm_roots_status_name(status)
    };
    addr32(ptr as usize)
}
/// Highest polynomial degree of the polynomial exports.
const POLY_MAX: usize = 128;
#[repr(C)]
struct PolyBuffers {
    coefficients: [f64; POLY_MAX + 1],
    re: [f64; POLY_MAX],
    im: [f64; POLY_MAX],
    errors: [f64; POLY_MAX],
    work: [f64; 3 * (POLY_MAX + 1)],
    sweeps: u32,
}
struct PolyStorage(UnsafeCell<PolyBuffers>);
// SAFETY: each instance has one thread; native callers must serialize all access.
unsafe impl Sync for PolyStorage {}
// SAFETY: the buffers hold only floats and one integer; zero is valid for every field.
static POLY: PolyStorage = PolyStorage(UnsafeCell::new(unsafe { core::mem::zeroed() }));
/// Address of a polynomial float buffer: 0 coefficients, 1 real parts, 2 imaginary parts,
/// 3 bounds, 4 work.
fn poly_floats(which: u32) -> *mut f64 {
    let cell = POLY.0.get();
    // SAFETY (each arm): only an address is formed; the static lives for the whole run.
    match which {
        0 => unsafe { core::ptr::addr_of_mut!((*cell).coefficients) }.cast::<f64>(),
        1 => unsafe { core::ptr::addr_of_mut!((*cell).re) }.cast::<f64>(),
        2 => unsafe { core::ptr::addr_of_mut!((*cell).im) }.cast::<f64>(),
        3 => unsafe { core::ptr::addr_of_mut!((*cell).errors) }.cast::<f64>(),
        _ => unsafe { core::ptr::addr_of_mut!((*cell).work) }.cast::<f64>(),
    }
}
fn poly_sweeps() -> *mut u32 {
    // SAFETY: only an address is formed.
    unsafe { core::ptr::addr_of_mut!((*POLY.0.get()).sweeps) }
}
/// Returns the address of a polynomial buffer: 0 coefficients (129 f64), 1 real parts, 2 imaginary
/// parts, 3 distance bounds (128 f64 each), 4 the sweep count (one u32). An unknown index gives 0.
#[unsafe(no_mangle)]
pub extern "C" fn rm_roots_wasm_poly_ptr(which: u32) -> u32 {
    match which {
        0..=3 => addr32(poly_floats(which) as usize),
        4 => addr32(poly_sweeps() as usize),
        _ => 0,
    }
}
/// Returns the highest degree that the polynomial exports accept (128).
#[unsafe(no_mangle)]
pub extern "C" fn rm_roots_wasm_poly_max_degree() -> u32 {
    addr32(POLY_MAX)
}
/// Returns the work length for a polynomial of `degree`, which is `3 (degree + 1)`.
#[unsafe(no_mangle)]
pub extern "C" fn rm_roots_wasm_polynomial_work_len(degree: u32) -> u32 {
    addr32(rm_roots_polynomial_work_len(degree as usize))
}
/// Roots of `a x^2 + b x + c` into the real-part and imaginary-part buffers (2 values each).
#[unsafe(no_mangle)]
pub extern "C" fn rm_roots_wasm_quadratic(a: f64, b: f64, c: f64) -> i32 {
    // SAFETY: both buffers hold at least 2 values; a null detail is allowed.
    unsafe {
        rm_roots_quadratic(
            a,
            b,
            c,
            poly_floats(1),
            poly_floats(2),
            core::ptr::null_mut(),
        )
    }
}
/// Roots of `a x^3 + b x^2 + c x + d` into the real-part and imaginary-part buffers (3 each).
#[unsafe(no_mangle)]
pub extern "C" fn rm_roots_wasm_cubic(a: f64, b: f64, c: f64, d: f64) -> i32 {
    // SAFETY: both buffers hold at least 3 values; a null detail is allowed.
    unsafe {
        rm_roots_cubic(
            a,
            b,
            c,
            d,
            poly_floats(1),
            poly_floats(2),
            core::ptr::null_mut(),
        )
    }
}
/// All roots of the polynomial in the coefficient buffer (`count` values, 2 to 129), into the
/// real-part and imaginary-part buffers; writes the sweep count. Status 4 keeps partial roots.
#[unsafe(no_mangle)]
pub extern "C" fn rm_roots_wasm_polynomial_roots(count: u32, max_iter: u32) -> i32 {
    let count = count as usize;
    if !(2..=POLY_MAX + 1).contains(&count) {
        return RM_ROOTS_WASM_INVALID_INPUT;
    }
    // SAFETY: the buffers hold POLY_MAX + 1, POLY_MAX and 3 (POLY_MAX + 1) values, enough for
    // `count`; the sweeps pointer is aligned and writable; a null detail is allowed.
    unsafe {
        rm_roots_polynomial(
            poly_floats(0),
            count,
            poly_floats(1),
            poly_floats(2),
            poly_floats(4),
            rm_roots_polynomial_work_len(count - 1),
            max_iter,
            poly_sweeps(),
            core::ptr::null_mut(),
        )
    }
}
/// Distance bounds of the roots in the real-part and imaginary-part buffers for the polynomial in
/// the coefficient buffer (`count` values, 2 to 129), into the bound buffer.
#[unsafe(no_mangle)]
pub extern "C" fn rm_roots_wasm_polynomial_errors(count: u32) -> i32 {
    let count = count as usize;
    if !(2..=POLY_MAX + 1).contains(&count) {
        return RM_ROOTS_WASM_INVALID_INPUT;
    }
    // SAFETY: the buffers hold at least `count` and `count - 1` values; a null detail is allowed.
    unsafe {
        rm_roots_polynomial_errors(
            poly_floats(0),
            count,
            poly_floats(1),
            poly_floats(2),
            poly_floats(3),
            core::ptr::null_mut(),
        )
    }
}
/// Returns the address of the static nul-terminated core version.
#[unsafe(no_mangle)]
pub extern "C" fn rm_roots_wasm_version() -> u32 {
    addr32(rm_roots_version() as usize)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ricemath_roots::{Options, Stop};
    std::thread_local! { static LAST: Cell<u32> = const { Cell::new(0) }; }
    fn cubic(h: u32, x: f64, out: &mut [f64; 3]) {
        LAST.set(h);
        *out = [x * x * x - 2.0 * x - 5.0, 3.0 * x * x - 2.0, 6.0 * x];
    }
    fn nested(h: u32, x: f64, out: &mut [f64; 3]) {
        if h == 42 {
            let xtol = rm_roots_wasm_default_xtol();
            let rtol = rm_roots_wasm_default_rtol();
            assert_eq!(
                rm_roots_wasm_solve(1, 17, 2.0, 3.0, 2.5, xtol, rtol, 100),
                0
            );
        }
        cubic(h, x, out);
    }
    macro_rules! bits {
        ($($a:expr => $b:expr),+ $(,)?) => { $(assert_eq!($a.to_bits(), $b.to_bits());)+ };
    }
    macro_rules! precision {
        ($t:ty; $solve:ident, $expand:ident; $r:tt, $b:tt; $xt:ident, $rt:ident, $mi:ident) => {{
            fn f(x: $t) -> $t {
                let x = f64::from(x);
                <$t as Scalar>::from_f64(x * x * x - 2.0 * x - 5.0)
            }
            fn methods(o: &Options<$t>) {
            for method in 0..8 {
                let expected = match method {
                    0 => ricemath_roots::bisect(f, 2.0, 3.0, o),
                    1 => ricemath_roots::brent(f, 2.0, 3.0, o),
                    2 => ricemath_roots::toms748(f, 2.0, 3.0, o),
                    3 => ricemath_roots::chandrupatla(f, 2.0, 3.0, o),
                    4 => ricemath_roots::itp(f, 2.0, 3.0, o),
                    5 => ricemath_roots::ridders(f, 2.0, 3.0, o),
                    6 => ricemath_roots::newton(
                        |x| {
                            let y = f64::from(x);
                            (f(x), <$t as Scalar>::from_f64(3.0 * y * y - 2.0))
                        },
                        2.0,
                        3.0,
                        2.5,
                        o,
                    ),
                    _ => ricemath_roots::halley(
                        |x| {
                            let y = f64::from(x);
                            (f(x), <$t as Scalar>::from_f64(3.0 * y * y - 2.0), <$t as Scalar>::from_f64(6.0 * y))
                        },
                        2.0,
                        3.0,
                        2.5,
                        o,
                    ),
                }
                .unwrap();
                assert_eq!(
                    $solve(method, u32::MAX, 2.0, 3.0, 2.5, o.xtol, o.rtol, o.max_iter),
                    0
                );
                // SAFETY: this single test is the only user of the buffers.
                let actual = unsafe { (*BUFFERS.0.get()).$r };
                bits!(actual.root => expected.root, actual.value => expected.value,
                    actual.lo => expected.bracket.0, actual.hi => expected.bracket.1);
                assert_eq!(
                    (actual.iterations, actual.evaluations),
                    (expected.iterations, expected.evaluations)
                );
                assert_eq!(
                    actual.stop,
                    match expected.stop {
                        Stop::ExactZero => 1,
                        Stop::Tolerance => 2,
                        Stop::NoProgress => 3,
                        _ => 0,
                    }
                );
                assert_eq!(LAST.get(), u32::MAX);
            }
            }
            fn errors(o: &Options<$t>) {
            // SAFETY: no other test accesses the buffers.
            let before = unsafe { (*BUFFERS.0.get()).$r };
            LAST.set(0);
            assert_eq!($solve(8, 17, 2.0, 3.0, 2.5, o.xtol, o.rtol, 100), 100);
            assert_eq!(LAST.get(), 0);
            assert_eq!($solve(0, 17, 3.0, 4.0, 3.5, o.xtol, o.rtol, 100), 1);
            assert_eq!($solve(0, 17, 2.0, 3.0, 2.5, -1.0, o.rtol, 100), 3);
            NATIVE_HOST.set(None);
            assert_eq!($solve(0, 17, 2.0, 3.0, 2.5, o.xtol, o.rtol, 100), 2);
            // SAFETY: exclusive test access; all error paths preserve the result.
            assert_eq!(unsafe { (*BUFFERS.0.get()).$r }, before);
            NATIVE_HOST.set(Some(cubic));
            assert_eq!($solve(0, 17, 2.0, 3.0, 2.5, o.xtol, o.rtol, 1), 4);
            // SAFETY: exclusive test access.
            let partial = unsafe { (*BUFFERS.0.get()).$r };
            assert!(partial.value.is_nan());
            assert_eq!((partial.iterations, partial.stop), (1, 0));
            }
            fn expand() {
            assert_eq!($expand(17, 0.0, 1.0, 2.0, 10), 0);
            let expected = ricemath_roots::expand_bracket(f, 0.0, 1.0, 2.0, 10).unwrap();
            // SAFETY: exclusive test access.
            let bracket = unsafe { (*BUFFERS.0.get()).$b };
            bits!(bracket.lo => expected.lo, bracket.hi => expected.hi,
                bracket.f_lo => expected.f_lo, bracket.f_hi => expected.f_hi);
            assert_eq!(bracket.evaluations, expected.evaluations);
            assert_eq!($expand(17, 0.0, 1.0, 1.0, 10), 3);
            // SAFETY: exclusive test access.
            assert_eq!(unsafe { (*BUFFERS.0.get()).$b }, bracket);
            }
            let o = Options::<$t>::default();
            assert_eq!(($xt(), $rt(), $mi()), (o.xtol, o.rtol, o.max_iter));
            methods(&o);
            errors(&o);
            expand();
        }};
    }
    #[test]
    fn methods_and_boundary_contract() {
        NATIVE_HOST.set(Some(cubic));
        precision!(f64; rm_roots_wasm_solve, rm_roots_wasm_expand; 0, 2;
            rm_roots_wasm_default_xtol, rm_roots_wasm_default_rtol, rm_roots_wasm_default_max_iter);
        precision!(f32; rm_roots_wasm_solve_f32, rm_roots_wasm_expand_f32; 1, 3;
            rm_roots_wasm_default_xtol_f32, rm_roots_wasm_default_rtol_f32, rm_roots_wasm_default_max_iter_f32);
        assert_eq!(size_of::<RmRootsResult<f64>>(), 48);
        assert_eq!(size_of::<RmRootsResult<f32>>(), 28);
        assert_eq!(size_of::<RmRootsBracket<f64>>(), 40);
        assert_eq!(size_of::<RmRootsBracket<f32>>(), 20);
        let solve = || rm_roots_wasm_solve(0, 42, 2.0, 3.0, 2.5, 2e-12, 1e-15, 100);
        NATIVE_HOST.set(Some(nested));
        assert_eq!(solve(), 0);
        // SAFETY: this test alone accesses the static; the outer result must win.
        let outer = unsafe { (*BUFFERS.0.get()).0 };
        NATIVE_HOST.set(Some(cubic));
        assert_eq!(solve(), 0);
        // SAFETY: this test alone accesses the static buffers.
        assert_eq!(outer, unsafe { (*BUFFERS.0.get()).0 });
        macro_rules! pointer {
            ($export:ident, $field:tt) => {
                assert_eq!(
                    $export(),
                    // SAFETY: only an address is formed; the static lives for the whole run.
                    addr32(unsafe { core::ptr::addr_of!((*BUFFERS.0.get()).$field) } as usize)
                );
            };
        }
        pointer!(rm_roots_wasm_result_ptr, 0);
        pointer!(rm_roots_wasm_result_ptr_f32, 1);
        pointer!(rm_roots_wasm_bracket_ptr, 2);
        pointer!(rm_roots_wasm_bracket_ptr_f32, 3);
        for status in 0..8 {
            assert_eq!(
                rm_roots_wasm_status_name(status),
                addr32(rm_roots_status_name(status) as usize)
            );
        }
        // The wasm ABI returns a 32-bit address, so the text is read only where that
        // address is a real pointer (32-bit targets). Elsewhere the check is skipped.
        #[cfg(target_pointer_width = "32")]
        {
            let text = unsafe {
                core::ffi::CStr::from_ptr(
                    rm_roots_wasm_status_name(100) as usize as *const core::ffi::c_char
                )
            };
            assert_eq!(text.to_bytes(), b"unknown_method");
        }
        #[cfg(not(target_pointer_width = "32"))]
        eprintln!("SKIP: 32-bit address text check needs a 32-bit target");
        assert_eq!(rm_roots_wasm_version(), addr32(rm_roots_version() as usize));
        NATIVE_HOST.set(None);
    }
}
