#[cfg(test)]
mod tests {
    use super::*;
    use ricemath_roots::{Options, Stop};
    std::thread_local! { static LAST: Cell<u32> = const { Cell::new(0) }; }
    fn cubic(h: u32, x: f64, out: &mut [f64; 3]) {
        LAST.set(h);
        *out = [x*x*x - 2.0*x - 5.0, 3.0*x*x - 2.0, 6.0*x];
    }
    macro_rules! precision {
        ($t:ty, $solve:ident, $expand:ident, $r:tt, $b:tt, $xt:ident, $rt:ident, $mi:ident) => {{
            let o = Options::<$t>::default();
            assert_eq!(($xt(), $rt(), $mi()), (o.xtol, o.rtol, o.max_iter));
            let f = |x: $t| { let x = f64::from(x); (x*x*x - 2.0*x - 5.0) as $t };
            for method in 0..8 {
                let expected = match method {
                    0 => ricemath_roots::bisect(f, 2.0, 3.0, &o),
                    1 => ricemath_roots::brent(f, 2.0, 3.0, &o),
                    2 => ricemath_roots::toms748(f, 2.0, 3.0, &o),
                    3 => ricemath_roots::chandrupatla(f, 2.0, 3.0, &o),
                    4 => ricemath_roots::itp(f, 2.0, 3.0, &o),
                    5 => ricemath_roots::ridders(f, 2.0, 3.0, &o),
                    6 => ricemath_roots::newton(|x| { let y = f64::from(x);
                        (f(x), (3.0*y*y - 2.0) as $t) }, 2.0, 3.0, 2.5, &o),
                    _ => ricemath_roots::halley(|x| { let y = f64::from(x);
                        (f(x), (3.0*y*y - 2.0) as $t, (6.0*y) as $t) }, 2.0, 3.0, 2.5, &o),
                }.unwrap();
                assert_eq!($solve(method, u32::MAX, 2.0, 3.0, 2.5, o.xtol, o.rtol, o.max_iter), 0);
                // SAFETY: this single test is the only user of the buffers.
                let actual = unsafe { (*BUFFERS.0.get()).$r };
                assert_eq!([actual.root.to_bits(), actual.value.to_bits(), actual.lo.to_bits(), actual.hi.to_bits()],
                    [expected.root.to_bits(), expected.value.to_bits(), expected.bracket.0.to_bits(), expected.bracket.1.to_bits()]);
                assert_eq!((actual.iterations, actual.evaluations), (expected.iterations, expected.evaluations));
                assert_eq!(actual.stop, match expected.stop { Stop::ExactZero => 1, Stop::Tolerance => 2, Stop::NoProgress => 3, _ => 0 });
                assert_eq!(LAST.get(), u32::MAX);
            }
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
            assert_eq!($expand(17, 0.0, 1.0, 2.0, 10), 0);
            let expected = ricemath_roots::expand_bracket(f, 0.0, 1.0, 2.0, 10).unwrap();
            // SAFETY: exclusive test access.
            let bracket = unsafe { (*BUFFERS.0.get()).$b };
            assert_eq!([bracket.lo.to_bits(), bracket.hi.to_bits(), bracket.f_lo.to_bits(), bracket.f_hi.to_bits()],
                [expected.lo.to_bits(), expected.hi.to_bits(), expected.f_lo.to_bits(), expected.f_hi.to_bits()]);
            assert_eq!(bracket.evaluations, expected.evaluations);
            assert_eq!($expand(17, 0.0, 1.0, 1.0, 10), 3);
            // SAFETY: exclusive test access.
            assert_eq!(unsafe { (*BUFFERS.0.get()).$b }, bracket);
        }};
    }
    #[test]
    fn methods_and_boundary_contract() {
        NATIVE_HOST.set(Some(cubic));
        precision!(f64, rm_roots_wasm_solve, rm_roots_wasm_expand, 0, 2,
            rm_roots_wasm_default_xtol, rm_roots_wasm_default_rtol, rm_roots_wasm_default_max_iter);
        precision!(f32, rm_roots_wasm_solve_f32, rm_roots_wasm_expand_f32, 1, 3,
            rm_roots_wasm_default_xtol_f32, rm_roots_wasm_default_rtol_f32, rm_roots_wasm_default_max_iter_f32);
        assert_eq!((size_of::<RmRootsResult<f64>>(), size_of::<RmRootsResult<f32>>()), (48, 28));
        assert_eq!((size_of::<RmRootsBracket<f64>>(), size_of::<RmRootsBracket<f32>>()), (40, 20));
        NATIVE_HOST.set(None);
    }
}
