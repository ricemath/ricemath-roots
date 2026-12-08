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
