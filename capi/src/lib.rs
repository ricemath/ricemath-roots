#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{offset_of, size_of};
    use core::ptr::{null, null_mut};

    macro_rules! precision_tests {
        ($name:ident, $t:ty, $bisect:ident, $defaults:ident) => {
            #[test]
            fn $name() {
                unsafe extern "C" fn cubic(x: $t, ctx: *mut c_void) -> $t {
                    // SAFETY: tests pass a live, exclusively accessed u32 counter.
                    unsafe { *ctx.cast::<u32>() += 1 };
                    x * x * x - 2.0 * x - 5.0
                }
                unsafe extern "C" fn positive(x: $t, _: *mut c_void) -> $t { x * x + 1.0 }
                unsafe extern "C" fn nan(_: $t, _: *mut c_void) -> $t { <$t>::NAN }
                let mut count = 0u32;
                let ctx = (&mut count as *mut u32).cast();
                let mut options = RmRootsOptions::<$t>::default();
                let mut out = RmRootsResult::<$t>::default();
                let core = Options::<$t>::default();
                // SAFETY: all non-null pointers refer to live aligned local values;
                // callbacks obey their contracts and ctx points to count.
                unsafe {
                    assert_eq!($defaults(null_mut()), RM_ROOTS_NULL_POINTER);
                    assert_eq!($defaults(&mut options), RM_ROOTS_OK);
                    assert_eq!((options.xtol, options.rtol, options.max_iter), (core.xtol, core.rtol, core.max_iter));
                    assert_eq!($bisect(Some(cubic), ctx, 2.0, 3.0, &options, &mut out), RM_ROOTS_OK);
                    let expected = ricemath_roots::bisect(|x: $t| x*x*x-2.0*x-5.0, 2.0, 3.0, &core).unwrap();
                    assert_eq!([out.root.to_bits(), out.value.to_bits(), out.lo.to_bits(), out.hi.to_bits()], [expected.root.to_bits(), expected.value.to_bits(), expected.bracket.0.to_bits(), expected.bracket.1.to_bits()]);
                    assert_eq!((out.iterations, out.evaluations, out.stop), (expected.iterations, expected.evaluations, RM_ROOTS_STOP_TOLERANCE));
                    assert_eq!(count, out.evaluations);
                    count = 0;
                    let sentinel = out;
                    assert_eq!($bisect(None, ctx, 2.0, 3.0, &options, &mut out), RM_ROOTS_NULL_POINTER);
                    assert_eq!($bisect(Some(cubic), ctx, 2.0, 3.0, null(), &mut out), RM_ROOTS_NULL_POINTER);
                    assert_eq!($bisect(Some(cubic), ctx, 2.0, 3.0, &options, null_mut()), RM_ROOTS_NULL_POINTER);
                    assert_eq!(count, 0);
                    assert_eq!(out, sentinel);
                    assert_eq!($bisect(Some(positive), null_mut(), -1.0, 1.0, &options, &mut out), RM_ROOTS_NO_SIGN_CHANGE);
                    assert_eq!(out, sentinel);
                    assert_eq!($bisect(Some(nan), null_mut(), -1.0, 1.0, &options, &mut out), RM_ROOTS_NON_FINITE_VALUE);
                    assert_eq!(out, sentinel);
                    options.max_iter = 0;
                    assert_eq!($bisect(Some(cubic), ctx, 2.0, 3.0, &options, &mut out), RM_ROOTS_INVALID_INPUT);
                    assert_eq!(count, 0);
                    assert_eq!(out, sentinel);
                    options.max_iter = 1;
                    assert_eq!($bisect(Some(cubic), ctx, 2.0, 3.0, &options, &mut out), RM_ROOTS_ITERATION_LIMIT);
                    let mut limited = core;
                    limited.max_iter = 1;
                    let Err(Error::IterationLimit { best, bracket, iterations, evaluations }) = ricemath_roots::bisect(|x: $t| x*x*x-2.0*x-5.0, 2.0, 3.0, &limited) else { panic!("expected iteration limit") };
                    assert_eq!([out.root.to_bits(), out.lo.to_bits(), out.hi.to_bits()], [best.to_bits(), bracket.0.to_bits(), bracket.1.to_bits()]);
                    assert_eq!((out.iterations, out.evaluations, out.stop), (iterations, evaluations, RM_ROOTS_STOP_NONE));
                    assert!(out.value.is_nan());
                    assert_eq!(count, evaluations);
                    out = sentinel;
                    assert_eq!(run(Some(cubic), &options, &mut out, |_, _| panic!("core panic")), RM_ROOTS_PANIC);
                    assert_eq!(out, sentinel);
                }
            }
        };
    }
    precision_tests!(f64_boundary, f64, rm_roots_bisect, rm_roots_options_default);
    precision_tests!(f32_boundary, f32, rm_roots_bisect_f32, rm_roots_options_default_f32);

    #[test]
    fn names_and_version() {
        for (code, name) in ["ok", "no_sign_change", "non_finite_value", "invalid_input", "iteration_limit", "null_pointer", "panic", "unknown_error"].iter().enumerate() {
            // SAFETY: status_name returns a static nul-terminated string.
            assert_eq!(unsafe { CStr::from_ptr(rm_roots_status_name(code as i32)) }.to_str().unwrap(), *name);
        }
        // SAFETY: both functions return static nul-terminated strings.
        unsafe {
            assert_eq!(CStr::from_ptr(rm_roots_status_name(99)), c"unknown");
            assert_eq!(CStr::from_ptr(rm_roots_version()).to_str().unwrap(), ricemath_roots::VERSION);
        }
        assert_eq!(stop_code(Stop::ExactZero), RM_ROOTS_STOP_EXACT_ZERO);
        assert_eq!(stop_code(Stop::NoProgress), RM_ROOTS_STOP_NO_PROGRESS);
    }

    #[test]
    fn layouts() {
        macro_rules! layout {
            ($s:ty, $size:expr, $($field:ident: $offset:expr),+) => {
                assert_eq!(size_of::<$s>(), $size);
                $(assert_eq!(offset_of!($s, $field), $offset);)+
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
