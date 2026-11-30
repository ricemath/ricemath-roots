//! Catalog comparisons between the C exports and the core for both float types.
#[path = "../../tests/common/mod.rs"]
mod common;

use common::Problem;
use ricemath_roots::{Error, Float, Options, Root, Stop};
use ricemath_roots_capi::*;
use std::ffi::c_void;

fn status<T>(r: &Result<T, Error<impl Float>>) -> i32 {
    match r {
        Ok(_) => 0,
        Err(Error::NoSignChange { .. }) => 1,
        Err(Error::NonFiniteValue { .. }) => 2,
        Err(Error::InvalidInput { .. }) => 3,
        Err(Error::IterationLimit { .. }) => 4,
        Err(e) => panic!("unexpected core error: {e}"),
    }
}

macro_rules! replay {
    ($module:ident, $t:ty, [$($c:ident => $core:ident),+], $newton:ident, $halley:ident, $expand:ident) => {
        mod $module {
            use super::*;
            unsafe extern "C" fn value(x: $t, ctx: *mut c_void) -> $t {
                // SAFETY: ctx borrows a live immutable Problem throughout each call.
                let p = unsafe { &*ctx.cast::<Problem>() };
                p.f(f64::from(x)) as $t
            }
            unsafe extern "C" fn d1(x: $t, ctx: *mut c_void, f: *mut $t, d: *mut $t) {
                // SAFETY: ctx is a live Problem; C supplies distinct writable outputs.
                unsafe {
                    let p = &*ctx.cast::<Problem>();
                    f.write(p.f(f64::from(x)) as $t);
                    d.write(p.d1(f64::from(x)).unwrap() as $t);
                }
            }
            unsafe extern "C" fn d2(x: $t, ctx: *mut c_void, f: *mut $t, d: *mut $t, dd: *mut $t) {
                // SAFETY: ctx is a live Problem; C supplies distinct writable outputs.
                unsafe {
                    d1(x, ctx, f, d);
                    dd.write((&*ctx.cast::<Problem>()).d2(f64::from(x)).unwrap() as $t);
                }
            }
            fn matches(code: i32, out: RmRootsResult<$t>, expected: Result<Root<$t>, Error<$t>>) -> bool {
                if code != status(&expected) { return false; }
                let (root, value, lo, hi, iterations, evaluations, stop) = match expected {
                    Ok(r) => (r.root, r.value, r.bracket.0, r.bracket.1, r.iterations, r.evaluations,
                        match r.stop {
                            Stop::ExactZero => 1,
                            Stop::Tolerance => 2,
                            Stop::NoProgress => 3,
                            _ => panic!("unexpected stop"),
                        }),
                    Err(Error::IterationLimit { best, bracket, iterations, evaluations }) =>
                        (best, <$t>::NAN, bracket.0, bracket.1, iterations, evaluations, 0),
                    Err(_) => return true,
                };
                out.root.to_bits() == root.to_bits()
                    && (if code == 4 { out.value.is_nan() } else { out.value.to_bits() == value.to_bits() })
                    && out.lo.to_bits() == lo.to_bits() && out.hi.to_bits() == hi.to_bits()
                    && out.iterations == iterations && out.evaluations == evaluations && out.stop == stop
            }
            #[test]
            fn catalog_matches_core() {
                let problems = common::catalog();
                assert_eq!(problems.len(), 204);
                let options = Options::<$t>::default();
                let c_options = RmRootsOptions { xtol: options.xtol, rtol: options.rtol, max_iter: options.max_iter };
                let mut failures = Vec::new();
                let mut counts = [0; 9];
                for p in &problems {
                    let ctx = std::ptr::from_ref(p).cast_mut().cast::<c_void>();
                    let a = <$t>::from_f64(p.a);
                    let b = <$t>::from_f64(p.b);
                    let f = |x: $t| p.f(f64::from(x)) as $t;
                    let mut index = 0;
                    $(
                        let expected = ricemath_roots::$core(f, a, b, &options);
                        let mut out = RmRootsResult::default();
                        // SAFETY: callback context and options live for the call; out is exclusively borrowed.
                        let code = unsafe { $c(Some(value), ctx, a, b, &c_options, &mut out) };
                        counts[index] += 1;
                        if !matches(code, out, expected) {
                            failures.push(format!("{} {} {}", p.id, stringify!($core), stringify!($t)));
                        }
                        index += 1;
                    )+
                    assert_eq!(index, 6);
                    if let Some(x0) = p.x0.filter(|_| p.family.has_derivatives()) {
                        let x0 = <$t>::from_f64(x0);
                        let mut out = RmRootsResult::default();
                        let expected = ricemath_roots::newton(|x: $t| (f(x), p.d1(f64::from(x)).unwrap() as $t), a, b, x0, &options);
                        // SAFETY: callbacks only read p and write the outputs supplied by C.
                        let code = unsafe { $newton(Some(d1), ctx, a, b, x0, &c_options, &mut out) };
                        counts[6] += 1;
                        if !matches(code, out, expected) { failures.push(format!("{} newton {}", p.id, stringify!($t))); }
                        let expected = ricemath_roots::halley(|x: $t| (f(x), p.d1(f64::from(x)).unwrap() as $t, p.d2(f64::from(x)).unwrap() as $t), a, b, x0, &options);
                        // SAFETY: same live context and exclusively borrowed result as above.
                        let code = unsafe { $halley(Some(d2), ctx, a, b, x0, &c_options, &mut out) };
                        counts[7] += 1;
                        if !matches(code, out, expected) { failures.push(format!("{} halley {}", p.id, stringify!($t))); }
                    }
                    let c = <$t>::midpoint(a, b);
                    let w = (b - a).abs() / 64.0;
                    let expected = ricemath_roots::expand_bracket(f, c - w, c + w, 2.0, 60);
                    let mut out = RmRootsBracket::default();
                    // SAFETY: p lives through the callback and out is exclusively borrowed.
                    let code = unsafe { $expand(Some(value), ctx, c - w, c + w, 2.0, 60, &mut out) };
                    counts[8] += 1;
                    let equal = code == status(&expected) && match expected {
                        Ok(r) => out.lo.to_bits() == r.lo.to_bits() && out.hi.to_bits() == r.hi.to_bits()
                            && out.f_lo.to_bits() == r.f_lo.to_bits() && out.f_hi.to_bits() == r.f_hi.to_bits()
                            && out.evaluations == r.evaluations,
                        Err(_) => true,
                    };
                    if !equal { failures.push(format!("{} expand_bracket {}", p.id, stringify!($t))); }
                }
                for (name, count) in [$(stringify!($core),)+ "newton", "halley", "expand_bracket"].into_iter().zip(counts) {
                    assert!(count > 0, "{name} was not called");
                    println!("{name} {}: {count} calls", stringify!($t));
                }
                assert!(failures.is_empty(), "C/core differences:\n{}", failures.join("\n"));
            }
        }
    };
}
replay!(double, f64, [rm_roots_bisect => bisect, rm_roots_brent => brent,
    rm_roots_toms748 => toms748, rm_roots_chandrupatla => chandrupatla,
    rm_roots_itp => itp, rm_roots_ridders => ridders], rm_roots_newton, rm_roots_halley, rm_roots_expand_bracket);
replay!(single, f32, [rm_roots_bisect_f32 => bisect, rm_roots_brent_f32 => brent,
    rm_roots_toms748_f32 => toms748, rm_roots_chandrupatla_f32 => chandrupatla,
    rm_roots_itp_f32 => itp, rm_roots_ridders_f32 => ridders], rm_roots_newton_f32, rm_roots_halley_f32, rm_roots_expand_bracket_f32);
