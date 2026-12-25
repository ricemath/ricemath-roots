//! C exports of the system solvers against the reference roots of `tests/systems_data`.
use core::ffi::c_void;
use core::ptr::{null, null_mut};
use ricemath_roots_capi::*;

const DATA: &str = include_str!("../../tests/systems_data/systems.tsv");

fn floats(s: &str) -> Vec<f64> {
    s.split(';')
        .filter(|t| !t.is_empty())
        .map(|t| t.parse().expect("float"))
        .collect()
}

/// The start point, the data and the root of a named case.
fn case(name: &str) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let line = DATA
        .lines()
        .find(|l| l.split('\t').next() == Some(name))
        .expect("case");
    let c: Vec<&str> = line.split('\t').collect();
    (floats(c[2]), floats(c[3]), floats(c[4]))
}

unsafe extern "C" fn rosenbrock(x: *const f64, out: *mut f64, _ctx: *mut c_void) -> i32 {
    // SAFETY: the solver passes 2 readable and 2 writable values.
    unsafe {
        *out = 10.0 * (*x.add(1) - *x * *x);
        *out.add(1) = 1.0 - *x;
    }
    1
}

unsafe extern "C" fn rosenbrock_jac(x: *const f64, out: *mut f64, _ctx: *mut c_void) -> i32 {
    // SAFETY: the solver passes 2 readable and 4 writable values.
    unsafe {
        *out = -20.0 * *x;
        *out.add(1) = 10.0;
        *out.add(2) = -1.0;
        *out.add(3) = 0.0;
    }
    1
}

unsafe extern "C" fn refuse(_x: *const f64, _out: *mut f64, _ctx: *mut c_void) -> i32 {
    0
}

unsafe extern "C" fn circle_f32(x: *const f32, out: *mut f32, _ctx: *mut c_void) -> i32 {
    // SAFETY: the solver passes 2 readable and 2 writable values.
    unsafe {
        *out = *x * *x + *x.add(1) * *x.add(1) - 4.0;
        *out.add(1) = *x * *x.add(1) - 1.0;
    }
    1
}

type SysFn = unsafe extern "C" fn(*const f64, *mut f64, *mut c_void) -> i32;

fn refuse_fn() -> SysFn {
    refuse
}

fn rosenbrock_fn() -> SysFn {
    rosenbrock
}

fn defaults() -> RmRootsSystemOptions<f64> {
    let mut o = RmRootsSystemOptions {
        f_tol: 0.0,
        x_tol: 0.0,
        max_evals: 0,
        scale: null(),
        step: null(),
    };
    // SAFETY: o is a valid writable options value.
    assert_eq!(unsafe { rm_roots_system_options_default(&raw mut o) }, 0);
    o
}

// Given the Rosenbrock case, When solved with and without a Jacobian, Then the root matches the
// reference to 1e-9 and the status is 0.
#[test]
fn rosenbrock_matches_reference() {
    let (x0, _, root) = case("rosenbrock");
    let o = defaults();
    for jac in [false, true] {
        let mut x = x0.clone();
        let mut fx = [0.0_f64; 2];
        let mut work = vec![0.0; rm_roots_system_work_len(2) as usize];
        let mut res = RmRootsSystemResult::<f64>::default();
        let mut err = std::mem::MaybeUninit::<RmRootsError<f64>>::uninit();
        // SAFETY: all pointers are valid for n = 2 and the work length.
        let status = unsafe {
            if jac {
                rm_roots_solve_system_with_jacobian(
                    Some(rosenbrock),
                    Some(rosenbrock_jac),
                    null_mut(),
                    2,
                    x.as_mut_ptr(),
                    fx.as_mut_ptr(),
                    &raw const o,
                    work.as_mut_ptr(),
                    u32::try_from(work.len()).unwrap(),
                    &raw mut res,
                    err.as_mut_ptr(),
                )
            } else {
                rm_roots_solve_system(
                    Some(rosenbrock),
                    null_mut(),
                    2,
                    x.as_mut_ptr(),
                    fx.as_mut_ptr(),
                    &raw const o,
                    work.as_mut_ptr(),
                    u32::try_from(work.len()).unwrap(),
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
}

// Given a callback that refuses the point, or n outside 1 to 50, When solved, Then status 3 and
// the detail holds the reason.
#[test]
fn invalid_input_is_status_three() {
    let o = defaults();
    let mut x = [1.0_f64, 1.0];
    let mut work = vec![0.0; 30];
    let mut res = RmRootsSystemResult::<f64>::default();
    for (n, f) in [(2_u32, refuse_fn()), (0, rosenbrock_fn())] {
        let mut err = std::mem::MaybeUninit::<RmRootsError<f64>>::uninit();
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
        assert_eq!(unsafe { err.assume_init() }.status, 3);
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
fn f32_circle_hyperbola() {
    let (x0, _, root) = case("circle_hyperbola");
    let mut o = RmRootsSystemOptions::<f32> {
        f_tol: 0.0,
        x_tol: 0.0,
        max_evals: 0,
        scale: null(),
        step: null(),
    };
    // SAFETY: o is a valid writable options value.
    assert_eq!(
        unsafe { rm_roots_system_options_default_f32(&raw mut o) },
        0
    );
    let mut x: Vec<f32> = x0.iter().map(|&v| v as f32).collect();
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
}
