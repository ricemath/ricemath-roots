//! Seeded property route, independent of the fixture catalog and replay helper.
use ricemath_roots::{Error, Float, Options, Root, Stop};

const CASES: usize = 2000;
const SOLVERS: [&str; 9] = [
    "bisect",
    "brent",
    "toms748",
    "chandrupatla",
    "itp",
    "ridders",
    "newton",
    "halley",
    "expand_bracket",
];
const SEEDS: [u64; 8] = [
    0x1248_369a_bcde_f017,
    0x5eed_0042_1729_abcd,
    0x9876_5432_10fe_dcba,
    0xabcd_4321_5555_ffff,
    0xcafe_f00d_1234_5678,
    0x1357_9bdf_2468_ace0,
    0xfeed_beef_3141_5926,
    0x2718_2818_2845_9045,
];

struct Rng(u64);
impl Rng {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }

    fn uniform(&mut self, lo: f64, hi: f64) -> f64 {
        // The 53-bit value is split into two exact u32 halves, so the sum is exact.
        let bits = self.next_u64() >> 11;
        let high = u32::try_from(bits >> 32).unwrap_or(u32::MAX);
        let low = u32::try_from(bits & 0xffff_ffff).unwrap_or(u32::MAX);
        let unit = f64::from(high) * 4_294_967_296.0 + f64::from(low);
        lo + (hi - lo) * (unit / 9_007_199_254_740_992.0)
    }
}

macro_rules! properties {
    ($module:ident, $t:ty) => {
        mod $module {
            use super::*;
            use ricemath_roots::{bisect, brent, chandrupatla, expand_bracket, halley, itp,
                newton, ridders, toms748};

            fn polynomial(x: $t, r: $t) -> ($t, $t, $t) {
                let q = 1.0 + x * x;
                let delta = x - r;
                (delta * q, q + delta * (2.0 * x), 4.0 * x + 2.0 * delta)
            }

            fn solve(
                name: &str, f: impl Fn($t) -> ($t, $t, $t), a: $t, b: $t,
            ) -> Result<Root<$t>, Error<$t>> {
                let o = Options::default();
                let value = |x| f(x).0;
                match name {
                    "bisect" => bisect(value, a, b, &o),
                    "brent" => brent(value, a, b, &o),
                    "toms748" => toms748(value, a, b, &o),
                    "chandrupatla" => chandrupatla(value, a, b, &o),
                    "itp" => itp(value, a, b, &o),
                    "ridders" => ridders(value, a, b, &o),
                    "newton" => newton(|x| { let (v, d, _) = f(x); (v, d) },
                        a, b, mid::<$t>(a, b), &o),
                    "halley" => halley(f, a, b, mid::<$t>(a, b), &o),
                    "expand_bracket" => {
                        let bracket = expand_bracket(value, a, b, 2.0, 60)?;
                        bisect(value, bracket.lo, bracket.hi, &o)
                    }
                    _ => panic!("unknown solver {name}"),
                }
            }

            // Every property checks 2000 problems per solver. Specialized bisection laws
            // also run bisection as a reference for each solver, rather than being skipped.
            fn cases(property: usize, mut check: impl FnMut(&str, $t, $t, $t, &mut Rng, &str)) {
                let seed = SEEDS[property];
                let mut rng = Rng(seed);
                let mut counts = [0; SOLVERS.len()];
                for (index, name) in SOLVERS.iter().enumerate() {
                    for case in 0..CASES {
                        let a = -from64::<$t>(rng.uniform(0.01, 100.0));
                        let b = from64::<$t>(rng.uniform(0.01, 100.0));
                        let random =
                            from64::<$t>(rng.uniform(f64::from(a), f64::from(b)));
                        let r = match case {
                            0 => a, 1 => b, 2 => 0.0,
                            3 => <$t as Float>::next_up(a),
                            4 => <$t as Float>::next_down(b),
                            _ => random,
                        };
                        let context = format!("{} {name} property={property} seed={seed:#x} case={case} a={a:?} b={b:?} r={r:?}", stringify!($t));
                        check(name, a, b, r, &mut rng, &context);
                        counts[index] += 1;
                    }
                }
                assert_eq!(counts, [CASES; SOLVERS.len()], "seed={seed:#x}");
            }

            fn ok(result: Result<Root<$t>, Error<$t>>, context: &str) -> Root<$t> {
                result.unwrap_or_else(|error| panic!("{context}: {error:?}"))
            }

            fn ulp(r: $t) -> $t {
                // The larger adjacent spacing also handles negative powers of two and zero.
                (<$t as Float>::next_up(r) - r)
                    .max(r - <$t as Float>::next_down(r))
            }

            // root_bracket_contains_r: the positive factor makes r the only sign change.
            #[test]
            fn root_bracket_contains_r() {
                cases(0, |name, a, b, r, _, context| {
                    let out = ok(solve(name, |x| polynomial(x, r), a, b), context);
                    let (lo, hi) = out.bracket;
                    assert!(lo <= out.root && out.root <= hi, "{context}: {out:?}");
                    match out.stop {
                        Stop::Tolerance | Stop::NoProgress =>
                            assert!(lo <= r && r <= hi, "{context}: {out:?}"),
                        Stop::ExactZero => assert_eq!(out.root, r, "{context}: {out:?}"),
                        _ => panic!("{context}: unknown stop"),
                    }
                });
            }

            // width_meets_tolerance: successful stopping means small or indivisible width.
            #[test]
            fn width_meets_tolerance() {
                cases(1, |name, a, b, r, _, context| {
                    let out = ok(solve(name, |x| polynomial(x, r), a, b), context);
                    let (lo, hi) = out.bracket;
                    match out.stop {
                        Stop::Tolerance => assert!(hi - lo <= Options::<$t>::default()
                            .tolerance(out.root), "{context}: {out:?}"),
                        Stop::NoProgress => assert!(hi.partial_cmp(&lo) == Some(core::cmp::Ordering::Equal)
                            || hi.partial_cmp(&<$t as Float>::next_up(lo))
                                == Some(core::cmp::Ordering::Equal),
                            "{context}: {out:?}"),
                        Stop::ExactZero => assert_eq!(out.root, r, "{context}: {out:?}"),
                        _ => panic!("{context}: unknown stop"),
                    }
                });
            }

            // value_is_f_at_root: the cached value must belong to the returned estimate.
            #[test]
            fn value_is_f_at_root() {
                cases(2, |name, a, b, r, _, context| {
                    let out = ok(solve(name, |x| polynomial(x, r), a, b), context);
                    assert_eq!(out.value.to_bits(), polynomial(out.root, r).0.to_bits(),
                        "{context}: {out:?}");
                });
            }

            // reflection: g(x) = -f(-x) has the unique root -r and mirrored derivatives.
            #[test]
            fn reflection() {
                cases(3, |name, a, b, r, _, context| {
                    let out = ok(solve(name, |x| {
                        let (v, d, dd) = polynomial(-x, r); (-v, d, -dd)
                    }, -b, -a), context);
                    let bound = 2.0 * Options::<$t>::default().tolerance(r) + 2.0 * ulp(r);
                    assert!((out.root + r).abs() <= bound, "{context}: {out:?} bound={bound}");
                });
            }

            // negation_bisect_bits: negating both signs preserves every bisection decision.
            #[test]
            fn negation_bisect_bits() {
                cases(4, |name, a, b, r, _, context| {
                    let f = |x| polynomial(x, r);
                    let negative = |x| { let (v, d, dd) = f(x); (-v, -d, -dd) };
                    let base = ok(solve("bisect", f, a, b), context);
                    let negated = ok(solve("bisect", negative, a, b), context);
                    assert_eq!(base.root.to_bits(), negated.root.to_bits(), "{context}");
                    let out = ok(solve(name, negative, a, b), context);
                    assert!((out.root - r).abs() <= Options::<$t>::default().tolerance(r)
                        + 2.0 * ulp(r), "{context}: {out:?}");
                });
            }

            // scale_invariance: exact binary scaling preserves signs and the unique root.
            #[test]
            fn scale_invariance() {
                cases(5, |name, a, b, r, rng, context| {
                    let exponent = (rng.next_u64() % 41) as i32 - 20;
                    let c = from64::<$t>(libm::scalbn(1.0, exponent));
                    let f = |x| polynomial(x, r);
                    let base = ok(solve(name, f, a, b), context);
                    let scaled = ok(solve(name, |x| {
                        let (v, d, dd) = f(x); (c * v, c * d, c * dd)
                    }, a, b), context);
                    if name == "bisect" {
                        assert_eq!(base.root.to_bits(), scaled.root.to_bits(),
                            "{context} exponent={exponent}");
                    } else {
                        assert!((scaled.root - r).abs() <= Options::<$t>::default().tolerance(r),
                            "{context}: {scaled:?} exponent={exponent}");
                    }
                });
            }

            // bisect_evaluation_bound: each evaluation after the ends halves the width.
            #[test]
            fn bisect_evaluation_bound() {
                cases(6, |name, a, b, r, _, context| {
                    let out = ok(solve("bisect", |x| polynomial(x, r), a, b), context);
                    let width = f64::from(b) - f64::from(a);
                    let bound = 2.0 + libm::ceil(libm::log2(width /
                        f64::from(Options::<$t>::default().xtol)));
                    assert!(f64::from(out.evaluations) <= bound, "{context}: {out:?} bound={bound}");
                    // Count the actual calls too, including combined derivative evaluations.
                    let calls = core::cell::Cell::new(0);
                    let tested = ok(solve(name, |x| {
                        calls.set(calls.get() + 1); polynomial(x, r)
                    }, a, b), context);
                    let extra = if name == "expand_bracket" {
                        // This adapter reports bisection counts; expansion calls are separate.
                        expand_bracket(|x| polynomial(x, r).0, a, b, 2.0, 60)
                            .unwrap_or_else(|e| panic!("{context}: {e:?}")).evaluations
                    } else { 0 };
                    assert_eq!(calls.get(), tested.evaluations + extra, "{context}");
                });
            }

            // expand_contains_start: symmetric doubling eventually passes the known root.
            #[test]
            fn expand_contains_start() {
                cases(7, |name, _, _, _, rng, context| {
                    let c = from64::<$t>(rng.uniform(-50.0, 50.0));
                    let d = from64::<$t>(rng.uniform(0.01, 1.0));
                    let sign = if rng.next_u64() & 1 == 0 { -1.0 } else { 1.0 };
                    let r = c + sign * d * from64::<$t>(rng.uniform(2.0, 1024.0));
                    let (a, b) = (c - d, c + d);
                    assert!(r < a || r > b, "{context}: c={c} d={d} r={r}");
                    let bracket = expand_bracket(|x| polynomial(x, r).0, a, b, 2.0, 60)
                        .unwrap_or_else(|e| panic!("{context}: c={c} d={d} r={r}: {e:?}"));
                    assert!(bracket.lo <= a && b <= bracket.hi
                        && bracket.lo <= r && r <= bracket.hi,
                        "{context}: c={c} d={d} r={r} bracket={bracket:?}");
                    let out = ok(solve(name, |x| polynomial(x, r), bracket.lo, bracket.hi), context);
                    assert!((out.root - r).abs() <= Options::<$t>::default().tolerance(r)
                        + 2.0 * ulp(r), "{context}: {out:?}");
                });
            }
        }
    };
}

properties!(double, f64);
properties!(single, f32);

fn from64<T: Float>(x: f64) -> T {
    T::from_f64(x)
}

fn mid<T: Float>(a: T, b: T) -> T {
    let m = (a + b) * T::HALF;
    if m.is_finite() {
        m
    } else {
        a * T::HALF + b * T::HALF
    }
}
