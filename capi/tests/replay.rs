//! Catalog comparisons between the C exports and the core for both float types.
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
use ricemath_roots::{Error, Float, Options, Root, Scalar, Stop};
use ricemath_roots_capi::*;

/// The status code of the C exports for a core result; -1 for an error kind the C side never returns.
fn status<T>(r: &Result<T, Error<impl Float>>) -> i32 {
    match r {
        Ok(_) => 0,
        Err(Error::NoSignChange { .. }) => 1,
        Err(Error::NonFiniteValue { .. }) => 2,
        Err(Error::InvalidInput { .. }) => 3,
        Err(Error::IterationLimit { .. }) => 4,
        Err(_) => -1,
    }
}

/// The stop code of the C exports for a core stop reason; -1 for a reason the C side never returns.
fn stop_code(stop: Stop) -> i32 {
    match stop {
        Stop::ExactZero => 1,
        Stop::Tolerance => 2,
        Stop::NoProgress => 3,
        _ => -1,
    }
}

/// Counters and failure messages of one replay.
#[derive(Default)]
struct Tally {
    failures: Vec<String>,
    counts: [u32; 9],
    detail_count: u32,
}

macro_rules! replay {
    ($module:ident, $t:ty, [$($c:ident, $cd:ident => $core:ident),+], $newton:ident, $nd:ident, $halley:ident, $hd:ident, $expand:ident) => {
        mod $module {
            use super::*;
            unsafe extern "C" fn value(x: $t, ctx: *mut c_void) -> $t {
                // SAFETY: ctx borrows a live immutable Problem throughout each call.
                let p = unsafe { &*ctx.cast::<Problem>() };
                <$t>::from_f64(p.f(f64::from(x)))
            }
            unsafe extern "C" fn d1(x: $t, ctx: *mut c_void, f: *mut $t, d: *mut $t) {
                // SAFETY: ctx is a live Problem; C supplies distinct writable outputs.
                unsafe {
                    let p = &*ctx.cast::<Problem>();
                    f.write(<$t>::from_f64(p.f(f64::from(x))));
                    d.write(<$t>::from_f64(p.d1(f64::from(x)).unwrap()));
                }
            }
            unsafe extern "C" fn d2(x: $t, ctx: *mut c_void, f: *mut $t, d: *mut $t, dd: *mut $t) {
                // SAFETY: ctx is a live Problem; C supplies distinct writable outputs.
                unsafe {
                    d1(x, ctx, f, d);
                    dd.write(<$t>::from_f64((&*ctx.cast::<Problem>()).d2(f64::from(x)).unwrap()));
                }
            }
            fn matches(code: i32, out: RmRootsResult<$t>, expected: Result<Root<$t>, Error<$t>>) -> bool {
                if code != status(&expected) { return false; }
                let (root, value, lo, hi, iterations, evaluations, stop) = match expected {
                    Ok(r) => (r.root, r.value, r.bracket.0, r.bracket.1, r.iterations, r.evaluations,
                        stop_code(r.stop)),
                    Err(Error::IterationLimit { best, bracket, iterations, evaluations }) =>
                        (best, <$t>::NAN, bracket.0, bracket.1, iterations, evaluations, 0),
                    Err(_) => return true,
                };
                out.root.to_bits() == root.to_bits()
                    && (if code == 4 { out.value.is_nan() } else { out.value.to_bits() == value.to_bits() })
                    && out.lo.to_bits() == lo.to_bits() && out.hi.to_bits() == hi.to_bits()
                    && out.iterations == iterations && out.evaluations == evaluations && out.stop == stop
            }
            fn empty_detail() -> RmRootsError<$t> {
                RmRootsError { status: -1, x: 0.0, value: 0.0, lo: 0.0, hi: 0.0,
                    f_lo: 0.0, f_hi: 0.0, reason: [1; 64] }
            }
            fn detail_matches(code: i32, detail: RmRootsError<$t>, expected: Result<Root<$t>, Error<$t>>) -> bool {
                let mut fields = [<$t>::NAN; 6];
                let mut reason = "";
                match expected {
                    Err(Error::NoSignChange { lo, hi, f_lo, f_hi }) => {
                        fields[2..].copy_from_slice(&[lo, hi, f_lo, f_hi]);
                    }
                    Err(Error::NonFiniteValue { x, value }) => { fields[0] = x; fields[1] = value; }
                    Err(Error::IterationLimit { best, bracket, .. }) => {
                        fields[0] = best; fields[2] = bracket.0; fields[3] = bracket.1;
                    }
                    Err(Error::InvalidInput { reason: text }) => reason = text,
                    // An unknown error kind has status -1 and so fails the status check below.
                    Ok(_) | Err(_) => {},
                }
                let floats = [detail.x, detail.value, detail.lo, detail.hi, detail.f_lo, detail.f_hi];
                code == status(&expected) && detail.status == code
                    && floats.into_iter().zip(fields).all(|(actual, expected)| {
                        if expected.is_nan() { actual.is_nan() } else { actual.to_bits() == expected.to_bits() }
                    })
                    && detail.reason.iter().enumerate().all(|(i, &byte)| {
                        u8::from_ne_bytes(byte.to_ne_bytes())
                            == reason.as_bytes().get(i).copied().filter(|_| i < 63).unwrap_or(0)
                    })
            }
            fn same_output(a: RmRootsResult<$t>, b: RmRootsResult<$t>) -> bool {
                [a.root, a.value, a.lo, a.hi].into_iter().zip([b.root, b.value, b.lo, b.hi])
                    .all(|(a, b)| a.to_bits() == b.to_bits())
                    && a.iterations == b.iterations && a.evaluations == b.evaluations && a.stop == b.stop
            }
            fn c_options(options: &Options<$t>) -> RmRootsOptions<$t> {
                RmRootsOptions { xtol: options.xtol, rtol: options.rtol, max_iter: options.max_iter }
            }
            /// Newton and Halley through the C exports, with and without the error detail.
            fn derivative_solvers(p: &Problem, ctx: *mut c_void, (a, b): ($t, $t), x0: $t,
                options: &Options<$t>, tally: &mut Tally) {
                let c_options = c_options(options);
                let f = |x: $t| <$t>::from_f64(p.f(f64::from(x)));
                let mut out = RmRootsResult::default();
                let expected = ricemath_roots::newton(|x: $t| (f(x), <$t>::from_f64(p.d1(f64::from(x)).unwrap())), a, b, x0, options);
                // SAFETY: callbacks only read p and write the outputs supplied by C.
                let code = unsafe { $newton(Some(d1), ctx, a, b, x0, &c_options, &mut out) };
                tally.counts[6] += 1;
                if !matches(code, out, expected) { tally.failures.push(format!("{} newton {}", p.id, stringify!($t))); }
                let mut detailed_out = RmRootsResult::default();
                let mut detail = empty_detail();
                // SAFETY: callbacks read a live Problem and receive distinct writable outputs.
                let detailed_code = unsafe { $nd(Some(d1), ctx, a, b, x0, &c_options, &mut detailed_out, &mut detail) };
                tally.detail_count += 1;
                if detailed_code != code || !same_output(out, detailed_out)
                    || !detail_matches(detailed_code, detail, expected) {
                    tally.failures.push(format!("{} newton detail {}", p.id, stringify!($t)));
                }
                let expected = ricemath_roots::halley(|x: $t| (f(x), <$t>::from_f64(p.d1(f64::from(x)).unwrap()), <$t>::from_f64(p.d2(f64::from(x)).unwrap())), a, b, x0, options);
                // SAFETY: same live context and exclusively borrowed result as above.
                let code = unsafe { $halley(Some(d2), ctx, a, b, x0, &c_options, &mut out) };
                tally.counts[7] += 1;
                if !matches(code, out, expected) { tally.failures.push(format!("{} halley {}", p.id, stringify!($t))); }
                let mut detailed_out = RmRootsResult::default();
                let mut detail = empty_detail();
                // SAFETY: callbacks read a live Problem and receive distinct writable outputs.
                let detailed_code = unsafe { $hd(Some(d2), ctx, a, b, x0, &c_options, &mut detailed_out, &mut detail) };
                tally.detail_count += 1;
                if detailed_code != code || !same_output(out, detailed_out)
                    || !detail_matches(detailed_code, detail, expected) {
                    tally.failures.push(format!("{} halley detail {}", p.id, stringify!($t)));
                }
            }
            /// Bracket expansion through the C export.
            fn expand(p: &Problem, ctx: *mut c_void, (a, b): ($t, $t), tally: &mut Tally) {
                let f = |x: $t| <$t>::from_f64(p.f(f64::from(x)));
                let c = <$t>::midpoint(a, b);
                let w = (b - a).abs() / 64.0;
                let expected = ricemath_roots::expand_bracket(f, c - w, c + w, 2.0, 60);
                let mut out = RmRootsBracket::default();
                // SAFETY: p lives through the callback and out is exclusively borrowed.
                let code = unsafe { $expand(Some(value), ctx, c - w, c + w, 2.0, 60, &mut out) };
                tally.counts[8] += 1;
                let equal = code == status(&expected) && match expected {
                    Ok(r) => out.lo.to_bits() == r.lo.to_bits() && out.hi.to_bits() == r.hi.to_bits()
                        && out.f_lo.to_bits() == r.f_lo.to_bits() && out.f_hi.to_bits() == r.f_hi.to_bits()
                        && out.evaluations == r.evaluations,
                    Err(_) => true,
                };
                if !equal { tally.failures.push(format!("{} expand_bracket {}", p.id, stringify!($t))); }
            }
            #[test]
            fn catalog_matches_core() {
                let problems = common::catalog();
                assert_eq!(problems.len(), 204);
                let options = Options::<$t>::default();
                let c_options = c_options(&options);
                let mut tally = Tally::default();
                for p in &problems {
                    let ctx = core::ptr::from_ref(p).cast_mut().cast::<c_void>();
                    let a = <$t>::from_f64(p.a);
                    let b = <$t>::from_f64(p.b);
                    let f = |x: $t| <$t>::from_f64(p.f(f64::from(x)));
                    let mut index = 0;
                    $(
                        let expected = ricemath_roots::$core(f, a, b, &options);
                        let mut out = RmRootsResult::default();
                        // SAFETY: callback context and options live for the call; out is exclusively borrowed.
                        let code = unsafe { $c(Some(value), ctx, a, b, &c_options, &mut out) };
                        tally.counts[index] += 1;
                        if !matches(code, out, expected) {
                            tally.failures.push(format!("{} {} {}", p.id, stringify!($core), stringify!($t)));
                        }
                        let mut detailed_out = RmRootsResult::default();
                        let mut detail = empty_detail();
                        // SAFETY: live context, readable options and distinct writable outputs.
                        let detailed_code = unsafe { $cd(Some(value), ctx, a, b, &c_options, &mut detailed_out, &mut detail) };
                        tally.detail_count += 1;
                        if detailed_code != code || !same_output(out, detailed_out)
                            || !detail_matches(detailed_code, detail, expected) {
                            tally.failures.push(format!("{} {} detail {}", p.id, stringify!($core), stringify!($t)));
                        }
                        let mut invalid_options = options;
                        invalid_options.max_iter = 0;
                        let invalid_c_options = RmRootsOptions { max_iter: 0, ..c_options };
                        for (label, end, opts, c_opts) in [
                            ("max_iter=0", b, &invalid_options, &invalid_c_options),
                            ("equal endpoints", a, &options, &c_options),
                            ("half bracket", <$t>::midpoint(a, b), &options, &c_options),
                        ] {
                            let expected = ricemath_roots::$core(f, a, end, opts);
                            let mut detailed_out = RmRootsResult::default();
                            let mut detail = empty_detail();
                            // SAFETY: same live context and distinct valid output storage.
                            let code = unsafe { $cd(Some(value), ctx, a, end, c_opts, &mut detailed_out, &mut detail) };
                            tally.detail_count += 1;
                            if !matches(code, detailed_out, expected) || !detail_matches(code, detail, expected)
                                || (label == "max_iter=0" && code != 3) {
                                tally.failures.push(format!("{} {} detail {label} {}", p.id, stringify!($core), stringify!($t)));
                            }
                        }
                        index += 1;
                    )+
                    assert_eq!(index, 6);
                    if let Some(x0) = p.x0.filter(|_| p.family.has_derivatives()) {
                        derivative_solvers(p, ctx, (a, b), <$t>::from_f64(x0), &options, &mut tally);
                    }
                    expand(p, ctx, (a, b), &mut tally);
                }
                for (name, count) in [$(stringify!($core),)+ "newton", "halley", "expand_bracket"].into_iter().zip(tally.counts) {
                    assert!(count > 0, "{name} was not called");
                    println!("{name} {}: {count} calls", stringify!($t));
                }
                println!("_detail {}: {} calls", stringify!($t), tally.detail_count);
                assert!(tally.failures.is_empty(), "C/core differences:\n{}", tally.failures.join("\n"));
            }
        }
    };
}
replay!(double, f64, [rm_roots_bisect, rm_roots_bisect_detail => bisect, rm_roots_brent, rm_roots_brent_detail => brent,
    rm_roots_toms748, rm_roots_toms748_detail => toms748, rm_roots_chandrupatla, rm_roots_chandrupatla_detail => chandrupatla,
    rm_roots_itp, rm_roots_itp_detail => itp, rm_roots_ridders, rm_roots_ridders_detail => ridders], rm_roots_newton, rm_roots_newton_detail, rm_roots_halley, rm_roots_halley_detail, rm_roots_expand_bracket);
replay!(single, f32, [rm_roots_bisect_f32, rm_roots_bisect_detail_f32 => bisect, rm_roots_brent_f32, rm_roots_brent_detail_f32 => brent,
    rm_roots_toms748_f32, rm_roots_toms748_detail_f32 => toms748, rm_roots_chandrupatla_f32, rm_roots_chandrupatla_detail_f32 => chandrupatla,
    rm_roots_itp_f32, rm_roots_itp_detail_f32 => itp, rm_roots_ridders_f32, rm_roots_ridders_detail_f32 => ridders], rm_roots_newton_f32, rm_roots_newton_detail_f32, rm_roots_halley_f32, rm_roots_halley_detail_f32, rm_roots_expand_bracket_f32);
