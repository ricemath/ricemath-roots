//! C exports of the system solvers against the reference roots of `tests/systems_data`.
use core::error::Error;
use core::ffi::c_void;
use core::mem::MaybeUninit;
use core::ptr::{null, null_mut};
use core::slice::{from_raw_parts, from_raw_parts_mut};
use core::str::FromStr;
use ricemath_roots_capi::*;

type Res = Result<(), Box<dyn Error>>;

const DATA: &str = include_str!("../../tests/systems_data/systems.tsv");

fn floats<T: FromStr>(s: &str) -> Result<Vec<T>, Box<dyn Error>> {
    s.split(';')
        .filter(|t| !t.is_empty())
        .map(|t| t.parse::<T>().map_err(|_| "bad float".into()))
        .collect()
}

/// The start point and the root of a named case.
fn case<T: FromStr>(name: &str) -> Result<(Vec<T>, Vec<f64>), Box<dyn Error>> {
    let line = DATA
        .lines()
        .find(|l| l.split('\t').next() == Some(name))
        .ok_or("case")?;
    let mut c = line.split('\t').skip(2);
    let start = floats(c.next().ok_or("start")?)?;
    let _data = c.next().ok_or("data")?;
    let root = floats(c.next().ok_or("root")?)?;
    Ok((start, root))
}

/// Views of the input and output values of a callback.
///
/// # Safety
/// `x` must be readable for `nx` values and `out` writable for `no` values.
unsafe fn views<'a, T>(x: *const T, nx: usize, out: *mut T, no: usize) -> (&'a [T], &'a mut [T]) {
    // SAFETY: the caller guarantees nx readable values.
    let xs = unsafe { from_raw_parts(x, nx) };
    // SAFETY: the caller guarantees no writable values.
    let os = unsafe { from_raw_parts_mut(out, no) };
    (xs, os)
}

unsafe extern "C" fn rosenbrock(x: *const f64, out: *mut f64, _ctx: *mut c_void) -> i32 {
    // SAFETY: the solver passes 2 readable and 2 writable values.
    let (xs, os) = unsafe { views(x, 2, out, 2) };
    let ([x0, x1], [o0, o1]) = (xs, os) else {
        return 0;
    };
    *o0 = 10.0 * (*x1 - *x0 * *x0);
    *o1 = 1.0 - *x0;
    1
}

unsafe extern "C" fn rosenbrock_jac(x: *const f64, out: *mut f64, _ctx: *mut c_void) -> i32 {
    // SAFETY: the solver passes 2 readable and 4 writable values.
    let (xs, os) = unsafe { views(x, 2, out, 4) };
    let ([x0, _], [a, b, c, d]) = (xs, os) else {
        return 0;
    };
    *a = -20.0 * *x0;
    *b = 10.0;
    *c = -1.0;
    *d = 0.0;
    1
}

unsafe extern "C" fn refuse(_x: *const f64, _out: *mut f64, _ctx: *mut c_void) -> i32 {
    0
}

unsafe extern "C" fn circle_f32(x: *const f32, out: *mut f32, _ctx: *mut c_void) -> i32 {
    // SAFETY: the solver passes 2 readable and 2 writable values.
    let (xs, os) = unsafe { views(x, 2, out, 2) };
    let ([x0, x1], [o0, o1]) = (xs, os) else {
        return 0;
    };
    *o0 = *x0 * *x0 + *x1 * *x1 - 4.0;
    *o1 = *x0 * *x1 - 1.0;
    1
}

type SysFn = unsafe extern "C" fn(*const f64, *mut f64, *mut c_void) -> i32;

fn defaults() -> RmRootsSystemOptions<f64> {
    let mut o = RmRootsSystemOptions {
        f_tol: 0.0,
        x_tol: 0.0,
        max_evals: 0,
        scale: null(),
        step: null(),
    };
    // SAFETY: o is a valid writable options value.
    let status = unsafe { rm_roots_system_options_default(&raw mut o) };
    assert_eq!(status, 0);
    o
}

// Given the Rosenbrock case, When solved with and without a Jacobian, Then the root matches the
// reference to 1e-9 and the status is 0.
#[test]
fn rosenbrock_matches_reference() -> Res {
    let (x0, root) = case::<f64>("rosenbrock")?;
    let o = defaults();
    for jac in [false, true] {
        let mut x = x0.clone();
        let mut fx = [0.0_f64; 2];
        let mut work = vec![0.0; usize::try_from(rm_roots_system_work_len(2))?];
        let work_len = u32::try_from(work.len())?;
        let mut res = RmRootsSystemResult::<f64>::default();
        let mut err = MaybeUninit::<RmRootsError<f64>>::uninit();
        let status = if jac {
            // SAFETY: all pointers are valid for n = 2 and the work length.
            unsafe {
                rm_roots_solve_system_with_jacobian(
                    Some(rosenbrock),
                    Some(rosenbrock_jac),
                    null_mut(),
                    2,
                    x.as_mut_ptr(),
                    fx.as_mut_ptr(),
                    &raw const o,
                    work.as_mut_ptr(),
                    work_len,
                    &raw mut res,
                    err.as_mut_ptr(),
                )
            }
        } else {
            // SAFETY: all pointers are valid for n = 2 and the work length.
            unsafe {
                rm_roots_solve_system(
                    Some(rosenbrock),
                    null_mut(),
                    2,
                    x.as_mut_ptr(),
                    fx.as_mut_ptr(),
                    &raw const o,
                    work.as_mut_ptr(),
                    work_len,
                    &raw mut res,
                    err.as_mut_ptr(),
                )
            }
        };
        assert_eq!(status, 0);
        assert!(
            x.iter().zip(&root).all(|(a, b)| (a - b).abs() < 1e-9),
            "{x:?}"
        );
        assert!(res.stop == 1 || res.stop == 2);
        assert_eq!(res.jacobian_evaluations > 0, jac);
    }
    Ok(())
}

// Given a callback that refuses the point, or n outside 1 to 50, When solved, Then status 3 and
// the detail holds the reason.
#[test]
fn invalid_input_is_status_three() {
    let o = defaults();
    let mut x = [1.0_f64, 1.0];
    let mut work = vec![0.0; 30];
    let mut res = RmRootsSystemResult::<f64>::default();
    let cases: [(u32, SysFn); 2] = [(2, refuse), (0, rosenbrock)];
    for (n, f) in cases {
        let mut err = MaybeUninit::<RmRootsError<f64>>::uninit();
        // SAFETY: all pointers are valid for the sizes given.
        let status = unsafe {
            rm_roots_solve_system(
                Some(f),
                null_mut(),
                n,
                x.as_mut_ptr(),
                null_mut(),
                &raw const o,
                work.as_mut_ptr(),
                30,
                &raw mut res,
                err.as_mut_ptr(),
            )
        };
        assert_eq!(status, 3);
        // SAFETY: detail is written for every status.
        let detail = unsafe { err.assume_init() };
        assert_eq!(detail.status, 3);
    }
    // A null callback is status 5.
    // SAFETY: the null callback is rejected before any use.
    let s = unsafe {
        rm_roots_solve_system(
            None,
            null_mut(),
            2,
            x.as_mut_ptr(),
            null_mut(),
            &raw const o,
            work.as_mut_ptr(),
            30,
            &raw mut res,
            null_mut(),
        )
    };
    assert_eq!(s, 5);
}

// Given the f32 variant on the circle and hyperbola case, When solved, Then the root is within 1e-3.
#[test]
fn f32_circle_hyperbola() -> Res {
    let (mut x, root) = case::<f32>("circle_hyperbola")?;
    let mut o = RmRootsSystemOptions::<f32> {
        f_tol: 0.0,
        x_tol: 0.0,
        max_evals: 0,
        scale: null(),
        step: null(),
    };
    // SAFETY: o is a valid writable options value.
    let dstatus = unsafe { rm_roots_system_options_default_f32(&raw mut o) };
    assert_eq!(dstatus, 0);
    let mut work = vec![0.0_f32; 30];
    let mut res = RmRootsSystemResult::<f32>::default();
    // SAFETY: all pointers are valid for n = 2.
    let status = unsafe {
        rm_roots_solve_system_f32(
            Some(circle_f32),
            null_mut(),
            2,
            x.as_mut_ptr(),
            null_mut(),
            &raw const o,
            work.as_mut_ptr(),
            30,
            &raw mut res,
            null_mut(),
        )
    };
    assert_eq!(status, 0);
    assert!(
        x.iter()
            .zip(&root)
            .all(|(a, b)| (f64::from(*a) - b).abs() < 1e-3),
        "{x:?}"
    );
    Ok(())
}
