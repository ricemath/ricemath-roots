//! Concurrent C calls compared bit for bit with serial catalog results.
#[path = "../../tests/common/mod.rs"]
mod common;

// The shared catalog and replay helpers serve every test file. Naming the items that this
// file does not call keeps them in use here without a lint suppression.
const _: () = {
    use common::replay::{Case, Probe, bisection_bound, replay};
    use ricemath_roots::{Error, Options, Root};
    type Outcome = Option<Result<Root<f64>, Error<f64>>>;
    type Solver = fn(&Case<'_, f64>, &Probe<'_, f64>, &Options<f64>) -> Outcome;
    let _ = replay::<f64, Solver, fn(&Case<'_, f64>) -> u32>;
    let _ = bisection_bound::<f64>;
    let _ = Probe::<f64>::f;
    let _ = Probe::<f64>::d1;
    let _ = Probe::<f64>::d2;
    let _ = |case: &Case<'_, f64>| case.x0;
};

use common::Problem;
use core::ffi::c_void;
use ricemath_roots::Options;
use ricemath_roots_capi::*;
use std::time::Instant;

unsafe extern "C" fn value(x: f64, ctx: *mut c_void) -> f64 {
    // SAFETY: ctx points to an immutable catalog problem alive throughout the call.
    unsafe { (&*ctx.cast::<Problem>()).f(x) }
}
unsafe extern "C" fn derivative(x: f64, ctx: *mut c_void, f: *mut f64, d: *mut f64) {
    // SAFETY: ctx is live for the call.
    let p = unsafe { &*ctx.cast::<Problem>() };
    // SAFETY: C supplies a distinct writable output pointer for the value.
    unsafe { f.write(p.f(x)) };
    // SAFETY: C supplies a distinct writable output pointer for the derivative.
    unsafe { d.write(p.d1(x).unwrap_or(f64::NAN)) };
}

#[derive(Debug, PartialEq, Eq)]
struct Snapshot {
    status: i32,
    floats: [u64; 4],
    iterations: u32,
    evaluations: u32,
    stop: i32,
}

fn results(p: &Problem) -> Vec<Snapshot> {
    let o = Options::<f64>::default();
    let options = RmRootsOptions {
        xtol: o.xtol,
        rtol: o.rtol,
        max_iter: o.max_iter,
    };
    let ctx = core::ptr::from_ref(p).cast_mut().cast::<c_void>();
    let mut results = Vec::new();
    for solver in 0..3 {
        if solver == 2 && (!p.family.has_derivatives() || p.x0.is_none()) {
            continue;
        }
        let mut out = RmRootsResult::default();
        let x0 = p.x0.unwrap_or(f64::NAN);
        let status = match solver {
            // SAFETY: all pointers are live, each result is thread-local, and callbacks only read p.
            0 => unsafe {
                rm_roots_brent(Some(value), ctx, p.a, p.b, &raw const options, &raw mut out)
            },
            // SAFETY: same as above.
            1 => unsafe {
                rm_roots_toms748(Some(value), ctx, p.a, p.b, &raw const options, &raw mut out)
            },
            // SAFETY: same as above.
            _ => unsafe {
                rm_roots_newton(
                    Some(derivative),
                    ctx,
                    p.a,
                    p.b,
                    x0,
                    &raw const options,
                    &raw mut out,
                )
            },
        };
        results.push(Snapshot {
            status,
            floats: [
                out.root.to_bits(),
                out.value.to_bits(),
                out.lo.to_bits(),
                out.hi.to_bits(),
            ],
            iterations: out.iterations,
            evaluations: out.evaluations,
            stop: out.stop,
        });
    }
    results
}

#[test]
fn concurrent_catalog_matches_serial() {
    let started = Instant::now();
    let problems = common::catalog();
    assert_eq!(problems.len(), 204);
    let baseline: Vec<_> = problems.iter().map(results).collect();
    std::thread::scope(|scope| {
        for thread in 0..4 {
            let problems = &problems;
            let baseline = &baseline;
            scope.spawn(move || {
                for repeat in 0..20 {
                    for offset in 0..problems.len() {
                        let index = (offset + thread * (problems.len() / 4)) % problems.len();
                        assert_eq!(results(&problems[index]), baseline[index],
                            "thread {thread}, repeat {repeat}, problem {} (Brent, TOMS 748, Newton)", problems[index].id);
                    }
                }
            });
        }
    });
    println!(
        "thread test: {:.6} seconds",
        started.elapsed().as_secs_f64()
    );
}
