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
fn sampled<T>(trace: &mut Vec<f64>, x: f64, value: T) -> T {
    trace.push(x);
    value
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
        |x| sampled(&mut trace, x, (x * x - 4.0, 2.0 * x, 2.0)),
        0.0,
        4.0,
        1.0,
        &options(0.0, 2),
    );
    assert!(r.is_err());
    assert_eq!(trace, [0.0, 4.0, 1.0, 13.0 / 7.0]);
}
#[test]
fn itp_truncates_linear_secant_toward_midpoint() {
    // Secant root 1, midpoint 2, truncation distance 0.8 in a width-4 bracket.
    let mut trace = Vec::new();
    let r = itp(
        |x| sampled(&mut trace, x, x - 1.0),
        0.0,
        4.0,
        &options(1.0, 1),
    );
    assert_eq!(trace, [0.0, 4.0, 1.8]);
    assert!(r.is_err());
}
#[test]
fn newton_uses_half_widths_for_its_two_step_safeguard() {
    let mut trace = Vec::new();
    let _ = newton(
        |x| sampled(&mut trace, x, (x * x - 4.0, 2.0 * x)),
        0.0,
        4.0,
        1.0,
        &options(0.0, 3),
    );
    assert_eq!(trace, [0.0, 4.0, 1.0, 2.5, 2.05]);
    trace.clear();
    // For x³-8 at x=8 the Newton step is 21/8, giving 43/8.
    // The retained width 35/8 exceeds half of 7, so next comes the midpoint 51/16.
    let _ = newton(
        |x| sampled(&mut trace, x, (x * x * x - 8.0, 3.0 * x * x)),
        1.0,
        8.0,
        8.0,
        &options(0.0, 3),
    );
    assert_eq!(trace, [1.0, 8.0, 8.0, 5.375, 3.1875]);
}
#[test]
fn rounded_newton_steps_at_either_end_are_bisected() {
    for x0 in [1.0, 4.0] {
        let mut trace = Vec::new();
        let _ = newton(
            |x| sampled(&mut trace, x, (x - 2.0, f64::MAX)),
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
        |x| sampled(&mut trace, x, (x - 1.0, if x == 8.0 { 1.75 } else { 3.0 })),
        0.0,
        8.0,
        8.0,
        &options(0.0, 3),
    );
    assert!(r.is_err());
    assert_eq!(trace, [0.0, 8.0, 8.0, 4.0, 3.0]);
}
#[test]
fn translated_linear_interpolation_has_the_exact_secant_root() {
    for origin in [-16.0, 1.0, 16.0] {
        let mut trace = Vec::new();
        let r = chandrupatla(
            |x| sampled(&mut trace, x - origin, x - origin - 1.0),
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
        |x| sampled(&mut trace, x, x - 0.25),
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
        |x| sampled(&mut trace, x, libm::sqrt(x) - 2.0),
        1.0,
        49.0,
        &options(0.0, 2),
    );
    assert_eq!(&trace[..3], &[1.0, 49.0, 25.0]);
    assert_eq!(trace.len(), 4);
    assert!((trace[3] - 4.0).abs() <= 16.0 * f64::EPSILON * 4.0);
}

#[test]
fn itp_projection_uses_the_absolute_tolerance_budget() {
    let mut trace = Vec::new();
    let r = itp(
        |x| {
            trace.push(x);
            if x < 3.5 {
                (x - 3.5) * f64::from_bits(1)
            } else {
                x - 3.5
            }
        },
        0.0,
        4.0,
        &options(2.5, 4),
    )
    .unwrap();
    assert_eq!(trace, [0.0, 4.0, 0.8, 1.5]);
    assert_eq!((r.bracket, r.stop), ((1.5, 4.0), Stop::Tolerance));
}
#[test]
fn itp_zero_absolute_tolerance_uses_the_documented_epsilon() {
    let mut reference = Vec::new();
    for xtol in [5.0 * f64::EPSILON, 0.0] {
        let mut trace = Vec::new();
        let _ = itp(
            |x| {
                trace.push(x);
                if x < 4.75 {
                    (x - 4.75) * f64::from_bits(1)
                } else {
                    x - 4.75
                }
            },
            3.0,
            5.0,
            &options(xtol, 8),
        );
        if xtol == 0.0 {
            assert_eq!(trace, reference);
        } else {
            reference = trace;
        }
    }
}
#[test]
fn itp_overflowing_width_matches_the_finite_scaled_problem() {
    let scale = f64::from_bits(2046_u64 << 52);
    let mut trace = Vec::new();
    let _ = itp(
        |x| sampled(&mut trace, x / scale, x / scale + 0.75),
        -scale,
        1.5 * scale,
        &options(0.5 * scale, 1),
    );
    assert_eq!(&trace[..2], &[-1.0, 1.5]);
    assert!((trace[2] + 0.25).abs() <= 8.0 * f64::EPSILON);
}
#[test]
fn ridders_decreasing_function_uses_the_positive_correction_direction() {
    let r = ridders(|x| 1.0 - x, 0.0, 4.0, &options(0.0, 2)).unwrap();
    assert_eq!((r.root, r.iterations, r.evaluations), (1.0, 1, 4));
}

#[test]
fn chandrupatla_rejects_normalized_roots_at_either_endpoint() {
    for (left, middle) in [
        (-f64::MAX, f64::from_bits(1)),
        (-f64::from_bits(1), f64::MAX / 2.0),
    ] {
        let mut trace = Vec::new();
        let _ = chandrupatla(
            |x| {
                sampled(
                    &mut trace,
                    x,
                    if x == 0.0 {
                        left
                    } else if x == 8.0 {
                        f64::MAX
                    } else {
                        middle
                    },
                )
            },
            0.0,
            8.0,
            &options(0.0, 2),
        );
        assert_eq!(trace, [0.0, 8.0, 4.0, 2.0]);
    }
}
#[test]
fn chandrupatla_admissibility_bounds_are_strict() {
    let q = libm::sqrt(0.5);
    for middle in [1.25 * (1.0 - q) - 0.25, 1.25 * q - 0.25] {
        let mut trace = Vec::new();
        let _ = chandrupatla(
            |x| {
                sampled(
                    &mut trace,
                    x,
                    if x == 0.0 {
                        -0.25
                    } else if x == 8.0 {
                        1.0
                    } else {
                        middle
                    },
                )
            },
            0.0,
            8.0,
            &options(0.0, 2),
        );
        assert_eq!(trace, [0.0, 8.0, 4.0, 2.0]);
    }
}
