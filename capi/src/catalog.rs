//! Optional catalog callbacks for binding tests; not part of the C API or its header.

#[path = "../../tests/common/mod.rs"]
mod common;
// The shared test module also holds the replay helpers of the solver tests. These references
// keep the items that this module does not call live, so no lint exception is needed. They
// are compile-time only.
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
use core::ffi::c_void;
use ricemath_roots::Scalar;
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

// Tests of mutation run 6: the boundary branches of the shared test catalog and the catalog
// length. `capi/tests/mutants_6_capi_mod.rs` compiles this file when the feature is off.
#[cfg(test)]
mod tests {
    use super::common::{Family, Problem, catalog};
    use super::rm_roots_catalog_len;

    /// The first catalog problem of a family.
    fn first_of(family: Family) -> Option<Problem> {
        catalog().into_iter().find(|p| p.family == family)
    }

    /// The point where `aps15` leaves its exponential branch (`aps15_cut` is private there).
    fn aps15_cut(p0: f64) -> f64 {
        2.0 * 1e-3 / (1.0 + p0)
    }

    /// Kills `x > aps15_cut(p0)` to `>=` in `Problem::f`: at the cut the value comes from the
    /// exponential, which for some parameters is not bit-equal to the constant `e - 1.859`.
    #[test]
    fn aps15_value_at_the_cut_is_from_the_exponential_branch() {
        let constant = core::f64::consts::E - 1.859;
        let mut problem = first_of(Family::Aps15).expect("aps15 is in the catalog");
        let mut differs = 0;
        for n in 1..=2000_u32 {
            let p0 = f64::from(n);
            problem.params = vec![p0];
            let cut = aps15_cut(p0);
            let at_cut = problem.f(cut);
            assert!((at_cut - constant).abs() < 1e-12, "p0 {p0}: {at_cut}");
            assert_eq!(
                problem.f(cut.next_up()).to_bits(),
                constant.to_bits(),
                "p0 {p0}"
            );
            if at_cut.to_bits() != constant.to_bits() {
                differs += 1;
            }
        }
        assert!(
            differs > 0,
            "no parameter shows the exponential branch at the cut"
        );
    }

    /// Kills `k * x` to `k + x` and `k / x` in `Problem::d2` for `aps15`: inside the bracket the
    /// second derivative is finite and is the slope of the first derivative.
    #[test]
    fn aps15_second_derivative_is_the_slope_of_the_first() {
        for problem in catalog().into_iter().filter(|p| p.family == Family::Aps15) {
            let x = aps15_cut(problem.params[0]) / 2.0;
            let h = x * 1e-4;
            let d2 = problem.d2(x).expect("aps15 has a second derivative");
            let up = problem.d1(x + h).expect("aps15 has a first derivative");
            let down = problem.d1(x - h).expect("aps15 has a first derivative");
            let slope = (up - down) / (2.0 * h);
            assert!(d2.is_finite() && d2 > 0.0, "{}: d2 {d2}", problem.id);
            assert!(
                ((d2 - slope) / d2).abs() < 1e-6,
                "{}: d2 {d2}, slope {slope}",
                problem.id
            );
        }
    }

    /// Kills `y > log(f64::MAX)` to `>=` in `aps13_y`: at a point where `1 / x^2` equals the
    /// bound exactly, the value is the tiny, non-zero quotient, not the overflow value 0.
    #[test]
    fn aps13_value_at_the_overflow_bound_is_not_zero() {
        let bound = libm::log(f64::MAX);
        let mut x = 1.0 / bound.sqrt();
        for _ in 0..100_000 {
            if 1.0 / (x * x) <= bound {
                break;
            }
            x = x.next_up();
        }
        while 1.0 / (x * x) < bound {
            x = x.next_down();
        }
        assert_eq!(
            (1.0 / (x * x)).to_bits(),
            bound.to_bits(),
            "no point at the bound near {x}"
        );
        let problem = first_of(Family::Aps13).expect("aps13 is in the catalog");
        for point in [x, -x] {
            let got = problem.f(point);
            assert!(got != 0.0 && got.is_finite(), "aps13 at {point}: {got}");
            let d1 = problem.d1(point).expect("aps13 has a first derivative");
            assert!(d1 != 0.0 && d1.is_finite(), "aps13 d1 at {point}: {d1}");
        }
        // Past the bound the value is the overflow value 0.
        assert_eq!(problem.f(x * 0.5).to_bits(), 0.0_f64.to_bits());
    }

    /// Mutation run 8. Kills `x < 0.0` to `x <= 0.0` in `Problem::f` for `aps15`: zero (and
    /// minus zero) is in the exponential branch, not in the constant branch. With a finite
    /// parameter both branches give the same bits at zero, so the test uses a parameter for
    /// which the exponential branch is not a number: no parameter (`param` gives NaN) and an
    /// infinite parameter (`inf * 0` is NaN). Just below zero the value stays the constant.
    #[test]
    fn aps15_zero_is_in_the_exponential_branch() {
        let constant = -0.859_f64;
        let mut problem = first_of(Family::Aps15).expect("aps15 is in the catalog");
        for zero in [0.0_f64, -0.0] {
            // A catalog parameter: both branches agree bit for bit at zero.
            assert_eq!(problem.f(zero).to_bits(), constant.to_bits(), "x {zero}");
        }
        for params in [Vec::new(), vec![f64::INFINITY]] {
            problem.params = params;
            for zero in [0.0_f64, -0.0] {
                let got = problem.f(zero);
                assert!(got.is_nan(), "params {:?}, x {zero}: {got}", problem.params);
            }
            let below = (-0.0_f64).next_down();
            assert_eq!(
                problem.f(below).to_bits(),
                constant.to_bits(),
                "params {:?}",
                problem.params
            );
        }
    }

    /// Kills the `catalog` body (`Vec::leak(Vec::new())`) and the constant returns 0 and 1 of
    /// `rm_roots_catalog_len`: the length is the length of the shared catalog, which has more
    /// than one problem.
    #[test]
    fn catalog_len_is_the_length_of_the_shared_catalog() {
        let expected = u32::try_from(catalog().len()).expect("catalog length fits u32");
        assert!(expected > 1, "the shared catalog has {expected} problems");
        assert_eq!(rm_roots_catalog_len(), expected);
        // A second call reads the cached catalog and gives the same length.
        assert_eq!(rm_roots_catalog_len(), expected);
    }
}
