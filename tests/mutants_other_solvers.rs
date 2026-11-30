//! Public boundary and evaluation-sequence contracts for the solver mutation audit.
use ricemath_roots::{
    Error, Float, Options, Stop, bisect, chandrupatla, expand_bracket, halley, itp, newton, ridders,
};

fn options(xtol: f64, max_iter: u32) -> Options<f64> {
    let mut o = Options::default();
    o.xtol = xtol;
    o.rtol = 0.0;
    o.max_iter = max_iter;
    o
}
#[test]
fn signed_zero_has_no_opposite_sign() {
    for zero in [0.0, -0.0] {
        for other in [-1.0, 1.0] {
            assert!(!<f64 as Float>::opposite_signs(other, zero));
            assert!(!<f32 as Float>::opposite_signs(other as f32, zero as f32));
        }
    }
}
#[test]
fn equal_residuals_choose_documented_endpoint() {
    let o = options(2.0, 1);
    for solve in [bisect, itp, ridders] {
        let r = solve(|x: f64| x - 1.0, 0.0, 2.0, &o).unwrap();
        assert_eq!((r.root, r.value, r.bracket), (0.0, -1.0, (0.0, 2.0)));
        assert_eq!(
            (r.stop, r.iterations, r.evaluations),
            (Stop::Tolerance, 0, 2)
        );
    }
    let r = newton(|x| (x - 1.0, 1.0), 0.0, 2.0, 1.0, &o).unwrap();
    assert_eq!((r.root, r.value, r.evaluations), (0.0, -1.0, 2));
}
#[test]
fn adjacent_endpoints_stop_without_reevaluation() {
    for lo in [1.0_f64, <f64 as Float>::next_up(1.0)] {
        let hi = <f64 as Float>::next_up(lo);
        for solve in [bisect, itp, ridders, chandrupatla] {
            let mut calls = 0;
            let r = solve(
                move |x| {
                    calls += 1;
                    assert!(calls <= 2);
                    if x == lo { -1.0 } else { 2.0 }
                },
                lo,
                hi,
                &options(0.0, 3),
            )
            .unwrap();
            assert_eq!(
                (r.stop, r.iterations, r.evaluations),
                (Stop::NoProgress, 0, 2)
            );
            assert_eq!(r.root.to_bits(), lo.to_bits());
        }
        let r = newton(
            |x| (if x == lo { -1.0 } else { 2.0 }, 1.0),
            lo,
            hi,
            lo,
            &options(0.0, 3),
        )
        .unwrap();
        assert_eq!(
            (r.stop, r.iterations, r.evaluations),
            (Stop::NoProgress, 0, 2)
        );
    }
}
#[test]
fn expansion_rejects_one_sided_overflow_before_calling_function() {
    let mut calls = 0;
    let r = expand_bracket(
        |_: f64| {
            calls += 1;
            1.0
        },
        0.0,
        f64::MAX,
        2.0,
        1,
    );
    assert!(matches!(r, Err(Error::InvalidInput { .. })));
    assert_eq!(calls, 2);
}
#[test]
fn newton_accepts_closed_upper_start() {
    let r = newton(|x| (x - 1.0, 1.0), 0.0, 2.0, 2.0, &options(0.0, 4)).unwrap();
    assert_eq!((r.root, r.iterations, r.evaluations), (1.0, 2, 4));
}
#[test]
fn halley_quadratic_step_is_exact() {
    // At x=1 for x²-4: Newton's step is -3/2 and Halley's correction is 7/4.
    // The next point is therefore 13/7, independently of the implementation.
    let mut trace = Vec::new();
    let r = halley(
        |x| {
            trace.push(x);
            (x * x - 4.0, 2.0 * x, 2.0)
        },
        0.0,
        4.0,
        1.0,
        &options(0.0, 2),
    );
    assert!(matches!(
        r,
        Err(Error::IterationLimit {
            iterations: 2,
            evaluations: 4,
            ..
        })
    ));
    assert_eq!(trace, [0.0, 4.0, 1.0, 13.0 / 7.0]);
}
#[test]
fn itp_truncates_linear_secant_toward_midpoint() {
    // Secant root 1, midpoint 2, truncation distance 0.8 in a width-4 bracket.
    let mut trace = Vec::new();
    let r = itp(
        |x| {
            trace.push(x);
            x - 1.0
        },
        0.0,
        4.0,
        &options(1.0, 1),
    );
    assert_eq!(trace, [0.0, 4.0, 1.8]);
    assert!(matches!(
        r,
        Err(Error::IterationLimit {
            best: 1.8,
            bracket: (0.0, 1.8),
            iterations: 1,
            evaluations: 3
        })
    ));
}
#[test]
fn itp_handles_overflowing_width_and_zero_absolute_tolerance() {
    for xtol in [0.0, 1.0] {
        let r = itp(|x: f64| x.signum(), -f64::MAX, f64::MAX, &options(xtol, 1));
        // signum(0) is +1; the first strictly interior point must be zero.
        assert!(matches!(
            r,
            Err(Error::IterationLimit {
                bracket: (_, 0.0),
                iterations: 1,
                evaluations: 3,
                ..
            })
        ));
    }
}

fn unit_trace(solver: usize, scale: f64, xtol: f64) -> Vec<f64> {
    let mut trace = Vec::new();
    let mut f = |x| {
        let y = x / scale;
        trace.push(y);
        y * y - 2.0
    };
    let o = options(xtol * scale, 6);
    match solver {
        0 => {
            let _ = bisect(&mut f, 0.0, 2.0 * scale, &o);
        }
        1 => {
            let _ = itp(&mut f, 0.0, 2.0 * scale, &o);
        }
        2 => {
            let _ = ridders(&mut f, 0.0, 2.0 * scale, &o);
        }
        _ => {
            let _ = chandrupatla(&mut f, 0.0, 2.0 * scale, &o);
        }
    }
    trace
}
#[test]
fn changing_units_preserves_solver_steps() {
    for solver in 0..4 {
        for xtol in [0.0, 0.125, 0.75] {
            let reference = unit_trace(solver, 1.0, xtol);
            for scale in [0.25, 8.0] {
                assert_eq!(unit_trace(solver, scale, xtol), reference);
            }
        }
    }
}
#[test]
fn derivative_units_preserve_steps() {
    for halley_mode in [false, true] {
        let mut reference = Vec::new();
        for scale in [1.0, 0.25, 8.0] {
            let mut trace = Vec::new();
            let mut f = |x| {
                let y = x / scale;
                trace.push(y);
                (y * y - 2.0, 2.0 * y / scale, 2.0 / (scale * scale))
            };
            let o = options(0.0, 6);
            if halley_mode {
                let _ = halley(&mut f, 0.0, 2.0 * scale, 0.5 * scale, &o);
            } else {
                let _ = newton(
                    |x| {
                        let (v, d, _) = f(x);
                        (v, d)
                    },
                    0.0,
                    2.0 * scale,
                    0.5 * scale,
                    &o,
                );
            }
            if scale == 1.0 {
                reference = trace;
            } else {
                assert_eq!(trace, reference);
            }
        }
    }
}
#[test]
fn rounded_newton_steps_at_either_end_are_bisected() {
    for x0 in [1.0, 4.0] {
        let mut trace = Vec::new();
        let _ = newton(
            |x| {
                trace.push(x);
                (x - 2.0, f64::MAX)
            },
            1.0,
            4.0,
            x0,
            &options(0.0, 2),
        );
        assert_eq!(trace, [1.0, 4.0, x0, 2.5]);
    }
}
#[test]
fn exactly_halved_newton_bracket_accepts_derivative_step() {
    // Prescribed derivatives make the second bracket exactly half the original width.
    let mut trace = Vec::new();
    let r = newton(
        |x| {
            trace.push(x);
            (x - 1.0, if x == 8.0 { 1.75 } else { 3.0 })
        },
        0.0,
        8.0,
        8.0,
        &options(0.0, 3),
    );
    assert!(matches!(
        r,
        Err(Error::IterationLimit {
            iterations: 3,
            evaluations: 5,
            ..
        })
    ));
    assert_eq!(trace, [0.0, 8.0, 8.0, 4.0, 3.0]);
}
#[test]
fn translated_linear_interpolation_has_the_exact_secant_root() {
    for origin in [-16.0, 1.0, 16.0] {
        let mut trace = Vec::new();
        let r = chandrupatla(
            |x| {
                trace.push(x - origin);
                x - origin - 1.0
            },
            origin,
            origin + 8.0,
            &options(0.0, 4),
        )
        .unwrap();
        assert_eq!(trace, [0.0, 8.0, 4.0, 1.0]);
        assert_eq!((r.root, r.iterations, r.evaluations), (origin + 1.0, 2, 4));
    }
}
#[test]
fn ridders_rejects_corrections_rounded_to_retained_endpoints() {
    for tiny_on_left in [false, true] {
        let mut trace = Vec::new();
        let _ = ridders(
            |x| {
                trace.push(x);
                if tiny_on_left {
                    if x == 0.0 { -f64::from_bits(1) } else { 1.0 }
                } else if x == 1.0 {
                    f64::from_bits(1)
                } else {
                    -1.0
                }
            },
            0.0,
            1.0,
            &options(0.0, 1),
        );
        assert_eq!(trace, [0.0, 1.0, 0.5]);
    }
}
#[test]
fn chandrupatla_keeps_a_tolerance_margin_from_the_endpoint() {
    let mut trace = Vec::new();
    let r = chandrupatla(
        |x| {
            trace.push(x);
            x - 0.25
        },
        0.0,
        8.0,
        &options(1.0, 4),
    )
    .unwrap();
    assert_eq!(trace, [0.0, 8.0, 4.0, 0.5]);
    assert_eq!(
        (r.root, r.bracket, r.stop),
        (0.5, (0.0, 0.5), Stop::Tolerance)
    );
}
#[test]
fn inverse_quadratic_interpolation_uses_all_three_ordinates() {
    // Inverse of sqrt(x)-2 is the quadratic (y+2)², whose zero ordinate is x=4.
    // Endpoints 1 and 49 and their midpoint 25 are all exact squares.
    let mut trace = Vec::new();
    let _ = chandrupatla(
        |x| {
            trace.push(x);
            libm::sqrt(x) - 2.0
        },
        1.0,
        49.0,
        &options(0.0, 2),
    );
    assert_eq!(&trace[..3], &[1.0, 49.0, 25.0]);
    assert_eq!(trace.len(), 4);
    assert!((trace[3] - 4.0).abs() <= 16.0 * f64::EPSILON * 4.0);
}
