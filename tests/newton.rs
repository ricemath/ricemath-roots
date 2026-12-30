//! Safeguarded derivative solvers replayed through routes O, X and P.

mod common;

use ricemath_roots::{
    Error, Float, Options, Stop, bisect,
    newton::{halley, newton},
};

macro_rules! solver_tests {
    ($module:ident, $solver:ident, $probe:ident, $tuple:expr) => {
        mod $module {
            use super::*;

            fn replay<T: Float>(rows: usize, all_bisection: u64) {
                let report = common::replay::replay::<T, _, _>(
                    |case, probe, options| {
                        case.problem.family.has_derivatives().then(|| {
                            $solver(
                                |x| probe.$probe(x),
                                case.a,
                                case.b,
                                case.x0.unwrap(),
                                options,
                            )
                        })
                    },
                    |case| 2 * common::replay::bisection_bound(case) + 1,
                );
                let baseline = common::replay::replay::<T, _, _>(
                    |case, probe, options| {
                        case.problem
                            .family
                            .has_derivatives()
                            .then(|| bisect(|x| probe.f(x), case.a, case.b, options))
                    },
                    common::replay::bisection_bound,
                );
                assert_eq!(report.rows, rows);
                assert_eq!(baseline.rows, rows);
                assert!(report.evaluations < baseline.evaluations);
                assert!(report.evaluations < all_bisection);
                eprintln!(
                    "{} {}: {report:?}; same-row bisection {} (all rows {all_bisection})",
                    stringify!($solver),
                    core::any::type_name::<T>(),
                    baseline.evaluations
                );
            }

            #[test]
            fn f64_replay_and_evaluation_total() {
                replay::<f64>(157, 9492);
            }

            #[test]
            fn f32_replay_and_evaluation_total() {
                replay::<f32>(147, 6156);
            }

            fn run(
                f: impl FnMut(f64) -> (f64, f64, f64),
                a: f64,
                b: f64,
                x: f64,
                o: &Options<f64>,
            ) -> Result<ricemath_roots::Root<f64>, Error<f64>> {
                let mut f = f;
                $solver(
                    |x| {
                        let v = f(x);
                        ($tuple)(v)
                    },
                    a,
                    b,
                    x,
                    o,
                )
            }

            #[test]
            fn errors() {
                let o = Options::default();
                assert!(matches!(
                    run(|x| (x * x + 1.0, 2.0 * x, 2.0), -1.0, 1.0, 0.0, &o),
                    Err(Error::NoSignChange { .. })
                ));
                for bad in [f64::NAN, f64::INFINITY] {
                    assert!(matches!(
                        run(|_| (bad, 1.0, 0.0), -1.0, 1.0, 0.0, &o),
                        Err(Error::NonFiniteValue { .. })
                    ));
                    assert!(matches!(
                        run(|x| (x, 1.0, 0.0), bad, 1.0, 0.0, &o),
                        Err(Error::InvalidInput { .. })
                    ));
                }
                for x0 in [-2.0, 2.0, f64::NAN, f64::INFINITY] {
                    assert!(matches!(
                        run(|x| (x, 1.0, 0.0), -1.0, 1.0, x0, &o),
                        Err(Error::InvalidInput { .. })
                    ));
                }
                let mut bad = o;
                bad.xtol = -1.0;
                assert!(matches!(
                    run(|x| (x, 1.0, 0.0), -1.0, 1.0, 0.0, &bad),
                    Err(Error::InvalidInput { .. })
                ));
                let mut short = o;
                short.max_iter = 1;
                assert!(matches!(
                    run(|x| (x * x - 2.0, 2.0 * x, 2.0), 0.0, 2.0, 1.0, &short),
                    Err(Error::IterationLimit {
                        iterations: 1,
                        evaluations: 3,
                        ..
                    })
                ));
                assert!(matches!(
                    run(
                        |x| (
                            if x.to_bits() == 0.5_f64.to_bits() {
                                f64::NAN
                            } else {
                                x
                            },
                            1.0,
                            0.0
                        ),
                        -1.0,
                        1.0,
                        0.5,
                        &o
                    ),
                    Err(Error::NonFiniteValue { x: 0.5, .. })
                ));
            }

            #[test]
            fn bisects_after_two_steps_without_halving() {
                let mut o = Options::default();
                o.max_iter = 3;
                let mut calls = Vec::new();
                let result = run(
                    |x| {
                        calls.push(x);
                        let fx = x - 0.9;
                        (fx, -100.0 * fx, 0.0)
                    },
                    0.0,
                    1.0,
                    0.1,
                    &o,
                );
                assert!(matches!(result, Err(Error::IterationLimit { .. })));
                assert_eq!(calls.len(), 5);
                assert!((calls[3] - 0.11).abs() < f64::EPSILON);
                assert_eq!(calls[4], {
                    let m = (calls[3] + 1.0) * 0.5;
                    if m.is_finite() {
                        m
                    } else {
                        calls[3] * 0.5 + 0.5
                    }
                });
            }

            #[test]
            fn safeguards_and_endpoints() {
                let o = Options::default();
                for derivative in [0.0, f64::NAN, f64::INFINITY, 1e-300, -1.0] {
                    let r = run(|x| (x * x - 2.0, derivative, 0.0), 2.0, 0.0, 1.5, &o).unwrap();
                    assert!((r.root - core::f64::consts::SQRT_2).abs() < 1e-11);
                }
                for (a, b, x0, count) in
                    [(1.0, 3.0, 2.0, 1), (0.0, 1.0, 0.5, 2), (0.0, 2.0, 1.0, 3)]
                {
                    let r = run(|x| (x - 1.0, 1.0, 0.0), a, b, x0, &o).unwrap();
                    assert_eq!(
                        (r.root, r.stop, r.evaluations),
                        (1.0, Stop::ExactZero, count)
                    );
                }
                let mut zero = o;
                zero.xtol = 0.0;
                zero.rtol = 0.0;
                let hi = <f64 as Float>::next_up(1.0);
                let r = run(
                    |x| {
                        (
                            if x.to_bits() == 1.0_f64.to_bits() {
                                -1.0
                            } else {
                                1.0
                            },
                            0.0,
                            0.0,
                        )
                    },
                    1.0,
                    hi,
                    1.0,
                    &zero,
                )
                .unwrap();
                assert_eq!((r.stop, r.evaluations), (Stop::NoProgress, 2));
            }
        }
    };
}

solver_tests!(newton_cases, newton, d1, |v: (f64, f64, f64)| (v.0, v.1));
solver_tests!(halley_cases, halley, d2, |v: (f64, f64, f64)| v);

#[test]
fn halley_refuses_invalid_second_derivatives_and_singular_correction() {
    for d2 in [f64::NAN, f64::INFINITY] {
        let mut calls = Vec::new();
        let r = halley(
            |x: f64| {
                calls.push(x);
                (x - 1.0, 1.0, d2)
            },
            0.0,
            3.0,
            0.0,
            &Options::default(),
        )
        .unwrap();
        assert!((r.root - 1.0).abs() < 1e-11);
        assert_eq!(calls[3], 1.5);
    }
}

#[test]
fn halley_takes_the_newton_step_when_the_correction_is_not_valid() {
    // Given f = x - 1 with f'' = -2 at x = 0, adj = 1 (|adj| >= 1), when halley makes the next
    // point, then it is the Newton step x = 1.
    let mut calls = Vec::new();
    let r = halley(
        |x: f64| {
            calls.push(x);
            (x - 1.0, 1.0, -2.0)
        },
        0.0,
        3.0,
        0.0,
        &Options::default(),
    )
    .unwrap();
    assert!((r.root - 1.0).abs() < 1e-11);
    assert_eq!(calls[3], 1.0);
}
