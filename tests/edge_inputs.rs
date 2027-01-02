//! Special floating-point inputs must return documented results without panicking.

use core::panic::AssertUnwindSafe;
use ricemath_roots::{Bracket, Error, Options, Root, Stop};
use std::panic::catch_unwind;

macro_rules! edge_inputs {
    ($module:ident, $t:ty) => {
        mod $module {
            use super::*;
            use ricemath_roots::{
                bisect,
                bracket::expand_bracket,
                brent::brent,
                chandrupatla::chandrupatla,
                itp::itp,
                newton::{halley, newton},
                ridders::ridders,
                toms748::toms748,
            };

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

            #[derive(Debug)]
            enum Answer {
                Root(Root<$t>),
                Bracket(Bracket<$t>),
            }

            fn checked<R>(name: &str, a: $t, b: $t, call: impl FnOnce() -> R) -> R {
                catch_unwind(AssertUnwindSafe(call))
                    .unwrap_or_else(|_| panic!("{name} panicked for [{a:?}, {b:?}]"))
            }

            fn run_with(
                name: &str,
                mut f: impl FnMut($t) -> $t,
                a: $t,
                b: $t,
                options: &Options<$t>,
                x0: $t,
            ) -> Result<Answer, Error<$t>> {
                checked(name, a, b, || {
                    let root = match name {
                        "bisect" => bisect(f, a, b, options),
                        "brent" => brent(f, a, b, options),
                        "toms748" => toms748(f, a, b, options),
                        "chandrupatla" => chandrupatla(f, a, b, options),
                        "itp" => itp(f, a, b, options),
                        "ridders" => ridders(f, a, b, options),
                        "newton" => newton(|x| (f(x), 1.0), a, b, x0, options),
                        "halley" => halley(|x| (f(x), 1.0, 0.0), a, b, x0, options),
                        "expand_bracket" => {
                            return expand_bracket(f, a, b, 2.0, 100).map(Answer::Bracket);
                        }
                        _ => panic!("unknown solver {name}"),
                    };
                    root.map(Answer::Root)
                })
            }

            fn run(name: &str, f: impl FnMut($t) -> $t, a: $t, b: $t) -> Result<Answer, Error<$t>> {
                let x0 = if a.is_finite() { a } else { 0.0 };
                run_with(name, f, a, b, &Options::default(), x0)
            }

            fn invalid(result: Result<Answer, Error<$t>>) -> &'static str {
                match result {
                    Err(Error::InvalidInput { reason }) => reason,
                    other => panic!("expected InvalidInput, got {other:?}"),
                }
            }

            // Given a nonfinite end, when each solver runs, then it rejects the input.
            #[test]
            fn nonfinite_ends() {
                for name in SOLVERS {
                    for bad in [<$t>::NAN, <$t>::INFINITY, <$t>::NEG_INFINITY] {
                        for (a, b) in [(bad, 1.0), (-1.0, bad)] {
                            invalid(run(name, |x| x, a, b));
                        }
                    }
                }
            }

            // Given invalid options, when a root solver runs, then it names the bad field.
            #[test]
            fn invalid_options() {
                for name in &SOLVERS[..8] {
                    for bad in [<$t>::NAN, <$t>::INFINITY, <$t>::NEG_INFINITY, -1.0] {
                        for field in ["xtol", "rtol"] {
                            let mut options = Options::default();
                            let expected = if field == "xtol" {
                                options.xtol = bad;
                                "xtol must be finite and at least 0"
                            } else {
                                options.rtol = bad;
                                "rtol must be finite and at least 0"
                            };
                            assert_eq!(
                                invalid(run_with(name, |x| x, -1.0, 1.0, &options, -1.0)),
                                expected,
                                "{name}, {field}={bad:?}"
                            );
                        }
                    }
                    let mut options = Options::default();
                    options.max_iter = 0;
                    assert_eq!(
                        invalid(run_with(name, |x| x, -1.0, 1.0, &options, -1.0)),
                        "max_iter must be at least 1",
                        "{name}"
                    );
                }
            }

            // Given a nonfinite endpoint value, when evaluated, then its end is reported.
            #[test]
            fn nonfinite_values() {
                for name in SOLVERS {
                    for bad in [<$t>::NAN, <$t>::INFINITY, <$t>::NEG_INFINITY] {
                        for end in [-1.0, 1.0] {
                            let result = run(
                                name,
                                |x| {
                                    if x.partial_cmp(&end) == Some(core::cmp::Ordering::Equal) {
                                        bad
                                    } else {
                                        x
                                    }
                                },
                                -1.0,
                                1.0,
                            );
                            match result {
                                Err(Error::NonFiniteValue { x, value }) => {
                                    assert_eq!(x, end, "{name}");
                                    assert!(
                                        value.partial_cmp(&bad) == Some(core::cmp::Ordering::Equal)
                                            || (value.is_nan() && bad.is_nan()),
                                        "{name}: {value:?}, expected {bad:?}"
                                    );
                                }
                                other => panic!("{name}, end={end}, value={bad:?}: {other:?}"),
                            }
                        }
                    }
                }
            }

            // Given a signed-zero end, when solving the identity, then it is an exact root.
            #[test]
            fn signed_zero() {
                for name in SOLVERS {
                    for (a, b) in [(-0.0, 1.0), (-1.0, -0.0)] {
                        match run(name, |x| x, a, b).unwrap() {
                            Answer::Root(r) => {
                                assert_eq!(r.stop, Stop::ExactZero, "{name}");
                                assert_eq!(r.root, 0.0, "{name}");
                            }
                            Answer::Bracket(r) => {
                                assert_eq!((r.lo, r.hi), (0.0, 0.0));
                                assert_eq!((r.f_lo, r.f_hi), (0.0, 0.0));
                            }
                        }
                    }
                }
            }

            // Given subnormal ends, when solving the identity, then the result stays inside.
            #[test]
            fn subnormal_bracket() {
                let s = <$t>::from_bits(1);
                for name in SOLVERS {
                    match run(name, |x| x, -s, s).unwrap() {
                        Answer::Root(r) => {
                            assert!(-s <= r.root && r.root <= s, "{name}: {r:?}");
                            assert!(
                                matches!(
                                    r.stop,
                                    Stop::ExactZero | Stop::Tolerance | Stop::NoProgress
                                ),
                                "{name}: {r:?}"
                            );
                        }
                        Answer::Bracket(r) => {
                            assert_eq!((r.lo, r.hi), (-s, s));
                            assert_eq!((r.f_lo, r.f_hi), (-s, s));
                        }
                    }
                }
            }

            // Given extreme ends, when solving x - 1, then the current outcome is stable.
            #[test]
            fn largest_bracket() {
                for name in SOLVERS {
                    let result = run(name, |x| x - 1.0, -<$t>::MAX, <$t>::MAX);
                    match (name, result) {
                        ("toms748" | "newton" | "halley", Ok(Answer::Root(r))) => {
                            assert!(
                                (r.root - 1.0).abs() <= Options::<$t>::default().tolerance(1.0),
                                "{name}: {r:?}"
                            );
                        }
                        (
                            "bisect" | "brent" | "chandrupatla" | "itp" | "ridders",
                            Err(Error::IterationLimit {
                                bracket,
                                iterations,
                                ..
                            }),
                        ) => {
                            assert!(bracket.0 <= 1.0 && 1.0 <= bracket.1, "{name}");
                            assert_eq!(iterations, Options::<$t>::default().max_iter, "{name}");
                        }
                        ("expand_bracket", Ok(Answer::Bracket(r))) => {
                            assert_eq!((r.lo, r.hi), (-<$t>::MAX, <$t>::MAX));
                            assert!(r.f_lo < 0.0 && r.f_hi > 0.0);
                        }
                        (_, other) => panic!("{name}: unexpected extreme outcome {other:?}"),
                    }
                }
            }

            // Given an invalid start, when Newton or Halley runs, then it rejects x0.
            #[test]
            fn invalid_derivative_start() {
                for name in ["newton", "halley"] {
                    for x0 in [<$t>::NAN, <$t>::INFINITY, <$t>::NEG_INFINITY, -2.0, 2.0] {
                        assert_eq!(
                            invalid(run_with(name, |x| x, -1.0, 1.0, &Options::default(), x0)),
                            "x0 must be finite and inside the bracket",
                            "{name}, x0={x0:?}"
                        );
                    }
                }
            }

            // Given invalid expansion controls or overflow, then typed errors are returned.
            #[test]
            fn expansion_controls() {
                for factor in [<$t>::NAN, <$t>::INFINITY, 1.0, 0.5] {
                    let result = checked("expand_bracket", 1.0, 2.0, || {
                        expand_bracket(|x: $t| x, 1.0, 2.0, factor, 10)
                    });
                    assert!(
                        matches!(result, Err(Error::InvalidInput { .. })),
                        "factor={factor:?}: {result:?}"
                    );
                }
                let (a, b) = (<$t>::MAX * 0.5, <$t>::MAX);
                let overflow = checked("expand_bracket", a, b, || {
                    expand_bracket(|x: $t| x, a, b, 2.0, 1)
                });
                assert!(
                    matches!(overflow, Err(Error::InvalidInput { .. })),
                    "{overflow:?}"
                );
                let no_steps = checked("expand_bracket", 1.0, 2.0, || {
                    expand_bracket(|x: $t| x, 1.0, 2.0, 2.0, 0)
                });
                assert!(
                    matches!(
                        no_steps,
                        Err(Error::NoSignChange {
                            lo: 1.0,
                            hi: 2.0,
                            f_lo: 1.0,
                            f_hi: 2.0,
                        })
                    ),
                    "{no_steps:?}"
                );
            }

            // Given one iteration, when solving x - 0.3, then the current outcome is stable.
            #[test]
            fn one_iteration() {
                let mut options = Options::default();
                options.max_iter = 1;
                for name in &SOLVERS[..8] {
                    let result = run_with(name, |x| x - 0.3, 0.0, 1.0, &options, 0.0);
                    match (*name, result) {
                        ("toms748" | "ridders", Ok(Answer::Root(r))) => {
                            assert_eq!(r.root, 0.3, "{name}");
                            assert_eq!(r.stop, Stop::ExactZero, "{name}");
                            assert_eq!(r.iterations, 1, "{name}");
                        }
                        (
                            "bisect" | "brent" | "chandrupatla" | "itp" | "newton" | "halley",
                            Err(Error::IterationLimit {
                                bracket,
                                iterations,
                                ..
                            }),
                        ) => {
                            assert!(bracket.0 <= 0.3 && 0.3 <= bracket.1, "{name}");
                            assert_eq!(iterations, 1, "{name}");
                        }
                        (_, other) => panic!("{name}: unexpected one-iteration outcome {other:?}"),
                    }
                }
            }
        }
    };
}

edge_inputs!(double, f64);
edge_inputs!(single, f32);

// not here: batch_kernel: processor-dependent diagnostic text has no numerical result.

macro_rules! numeric_edges {
    ($module:ident, $t:ty) => {
        mod $module {
            use num_core::Dual;
            use ricemath_roots::{batch::*, polynomial::*, system::*, *};

            #[test]
            fn polynomial_and_implicit_nonfinite_inputs_are_rejected() {
                let zero: $t = 0.0;
                let o = Options::<$t>::default();
                for bad in [<$t>::NAN, <$t>::INFINITY, <$t>::NEG_INFINITY] {
                    for coefficients in [[bad, 1.0, 1.0], [1.0, bad, 1.0], [1.0, 1.0, bad]] {
                        assert!(
                            quadratic_roots(coefficients[0], coefficients[1], coefficients[2])
                                .is_err()
                        );
                        assert!(
                            polynomial_roots(
                                &coefficients,
                                &mut [Complex::new(0.0, 0.0); 2],
                                &mut [0.0; 64],
                                &o
                            )
                            .is_err()
                        );
                        assert!(
                            polynomial_root_errors(
                                &coefficients,
                                &[Complex::new(0.0, 0.0); 2],
                                &mut [0.0; 2]
                            )
                            .is_err()
                        );
                    }
                    for coefficients in [
                        [bad, 1.0, 1.0, 1.0],
                        [1.0, bad, 1.0, 1.0],
                        [1.0, 1.0, bad, 1.0],
                        [1.0, 1.0, 1.0, bad],
                    ] {
                        assert!(
                            cubic_roots(
                                coefficients[0],
                                coefficients[1],
                                coefficients[2],
                                coefficients[3]
                            )
                            .is_err()
                        );
                    }
                    let residual = Dual::<$t, 1>::new(0.0, [1.0]);
                    assert!(attach_derivative(bad, residual, 1.0).is_none());
                    assert!(attach_derivative(1.0, residual, bad).is_none());
                    assert!(attach_derivative(1.0, Dual::<$t, 1>::new(bad, [1.0]), 1.0).is_none());
                }
                for zero in [0.0, -0.0] {
                    assert!(attach_derivative(1.0, Dual::<$t, 1>::new(0.0, [1.0]), zero).is_none());
                }
                assert_eq!(polynomial_roots_work_len(0), 3);
                let z = Complex::new(-zero, <$t>::from_bits(1));
                assert!(z.re.is_sign_negative());
                assert_eq!(z.im.to_bits(), 1);
            }

            #[test]
            fn system_errors_and_numeric_accessors() {
                let zero: $t = 0.0;
                let mut work = [zero; 13];
                assert_eq!(work_len(0), 0);
                for bad in [<$t>::NAN, <$t>::INFINITY, <$t>::NEG_INFINITY] {
                    let mut x = [bad];
                    let f = |x: &[$t], out: &mut [$t]| {
                        out[0] = x[0];
                        true
                    };
                    let jac = |_: &[$t], out: &mut [$t]| {
                        out[0] = 1.0;
                        true
                    };
                    assert!(solve_system(f, &mut x, &SystemOptions::default(), &mut work).is_err());
                    assert!(
                        solve_system_with_jacobian(
                            f,
                            jac,
                            &mut x,
                            &SystemOptions::default(),
                            &mut work
                        )
                        .is_err()
                    );
                }
                let mut x = [-zero];
                let r = solve_system(
                    |x, out| {
                        out[0] = x[0];
                        true
                    },
                    &mut x,
                    &SystemOptions::default(),
                    &mut work,
                )
                .unwrap();
                assert_eq!(SystemRoot::x(&r)[0].to_bits(), (-zero).to_bits());
                assert_eq!(SystemRoot::f(&r)[0].to_bits(), (-zero).to_bits());
                let o = Options::<$t>::default();
                assert!(Options::validate(&o).is_ok());
                assert!(Options::tolerance(&o, <$t>::NAN).is_nan());
                assert!(!Options::converged(&o, <$t>::NAN, 1.0, 0.0));
                assert_eq!(Options::tolerance(&o, -0.0), Options::tolerance(&o, 0.0));
            }

            #[test]
            fn batch_rejects_lengths_and_reports_nonfinite_lanes() {
                let o = Options::<$t>::default();
                let blank = Err(Error::InvalidInput { reason: "unset" });
                let f = |_: usize, xs: &[$t], ys: &mut [$t]| {
                    ys.copy_from_slice(xs);
                };
                assert!(bisect_batch(f, &[1.0], &[], &o, &mut [blank]).is_err());
                assert!(chandrupatla_batch(f, &[1.0], &[], &o, &mut [blank]).is_err());
                let a = [<$t>::NAN, <$t>::NEG_INFINITY, -0.0, -<$t>::from_bits(1)];
                let b = [1.0, <$t>::INFINITY, 0.0, <$t>::from_bits(1)];
                for out in [&mut [blank; 4], &mut [blank; 4]] {
                    // Both methods must preserve errors per lane and signed-zero/subnormal roots.
                    bisect_batch(f, &a, &b, &o, out).unwrap();
                    assert!(out[0].is_err() && out[1].is_err());
                    assert!(out[2].is_ok() && out[3].is_ok());
                    chandrupatla_batch(f, &a, &b, &o, out).unwrap();
                    assert!(out[0].is_err() && out[1].is_err());
                    assert!(out[2].is_ok() && out[3].is_ok());
                }
            }
        }
    };
}
numeric_edges!(numeric_f32, f32);
numeric_edges!(numeric_f64, f64);

#[test]
fn integer_api_empty_zero_and_invalid_rationals() {
    use ricemath_roots::sturm::*;
    let blank = RefinedRoot {
        root: 0.0,
        width: 0.0,
    };
    for c in [&[][..], &[0][..]] {
        assert!(square_free_part(c, &mut [0; 3]).is_err());
        assert!(sturm_sequence(c, &mut [[0; 31]; 31]).is_err());
        assert!(has_multiple_root(c).is_err());
        assert!(count_real_roots(c).is_err());
        assert!(count_real_roots_in(c, -1, 1, 1, 1).is_err());
        assert!(count_positive_roots(c).is_err());
        assert!(count_negative_roots(c).is_err());
        assert!(root_bound(c).is_err());
        assert!(isolate_real_roots(c, &mut [(0.0, 0.0); 3]).is_err());
        assert!(refine_real_roots(c, &[], 0.0, &mut [blank; 3]).is_err());
        assert!(real_roots(c, &mut [blank; 3]).is_err());
        assert_eq!(sign_changes(c), 0);
    }
    assert!(count_real_roots_rational(&[1, 1], &[1, 0]).is_err());
    assert!(count_real_roots_in_rational(&[1, 1], &[1, 0], -1, 1, 1, 1).is_err());
    assert!(count_real_roots_in(&[-1, 0, 1], -1, 0, 1, 1).is_err());
}

#[test]
fn polynomial_scaling_and_sturm_count_agree() {
    use ricemath_roots::{polynomial::*, sturm::*};
    for scale in [1.0_f64, -1.0, 8.0, -0.5] {
        let a = quadratic_roots(7.0 * scale, 3.0 * scale, -17.0 * scale).unwrap();
        let b = quadratic_roots(7.0, 3.0, -17.0).unwrap();
        assert_eq!(a, b);
    }
    assert_eq!(count_real_roots(&[-17, 3, 7]), Ok(2));
    assert_eq!(count_positive_roots(&[-17, 3, 7]), Ok(1));
    assert_eq!(count_negative_roots(&[-17, 3, 7]), Ok(1));
}

#[test]
fn uncertain_root_forms_refuse_a_double_root_and_pass_plain_errors() {
    use num_core::measured::Measured;
    use ricemath_roots::polynomial::{RootsUError, cubic_roots_u, quadratic_roots_u};
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    assert!(quadratic_roots_u(m(1.0, 0.0), m(-2.0, 0.1), m(1.0, 0.0)).is_err());
    assert!(matches!(
        cubic_roots_u(m(0.0, 0.1), m(1.0, 0.1), m(1.0, 0.1), m(1.0, 0.1)),
        Err(RootsUError::Roots(_))
    ));
}
