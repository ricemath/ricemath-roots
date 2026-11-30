//! Public observations of interpolation, safeguards, and cycle accounting.
use ricemath_roots::toms748::toms748;
use ricemath_roots::{Error, Options, Stop};

fn options(xtol: f64, max_iter: u32) -> Options<f64> {
    let mut o = Options::default();
    o.xtol = xtol;
    o.rtol = 0.0;
    o.max_iter = max_iter;
    o
}

#[test]
fn first_secant_and_iteration_limit_are_exact() {
    // The secant through (0,-1),(4,3) meets the axis at 1.
    let mut calls = Vec::new();
    let r = toms748(
        |x| {
            calls.push(x);
            x - 1.0
        },
        0.0,
        4.0,
        &options(0.0, 1),
    )
    .unwrap();
    assert_eq!(calls, [0.0, 4.0, 1.0]);
    assert_eq!(
        (r.root, r.value, r.iterations, r.evaluations, r.stop),
        (1.0, 0.0, 1, 3, Stop::ExactZero)
    );
    let r = toms748(|x| x * x - 2.0, 0.0, 2.0, &options(0.0, 1));
    assert_eq!(
        r,
        Err(Error::IterationLimit {
            best: 1.0,
            bracket: (1.0, 2.0),
            iterations: 1,
            evaluations: 3
        })
    );
}

#[test]
fn tolerance_selects_the_smaller_residual_including_ties() {
    for (left, right, expected) in [(-1.0, 1.0, 0.0), (-2.0, 1.0, 4.0), (-1.0, 2.0, 0.0)] {
        let r = toms748(
            |x| if x == 0.0 { left } else { right },
            0.0,
            4.0,
            &options(4.0, 1),
        )
        .unwrap();
        assert_eq!(
            (r.root, r.iterations, r.evaluations, r.stop),
            (expected, 0, 2, Stop::Tolerance)
        );
    }
}

#[test]
fn secant_is_kept_a_half_tolerance_from_each_endpoint() {
    for (a, b, root, expected) in [
        (0.0, 8.0, 0.25, 1.0),
        (0.0, 8.0, 7.75, 7.0),
        (-8.0, 0.0, -7.75, -7.0),
        (-8.0, 0.0, -0.25, -1.0),
    ] {
        let mut calls = Vec::new();
        let _ = toms748(
            |x| {
                calls.push(x);
                x - root
            },
            a,
            b,
            &options(2.0, 1),
        );
        assert_eq!(calls, [a, b, expected]);
    }
}

#[test]
fn interpolation_respects_affine_changes_of_units() {
    // Powers of two preserve the exact polynomial and all binary arithmetic.
    for power in [2, 3, 5, 9] {
        for tolerance in [0.0, 0.125, 0.5] {
            for limit in [1, 2, 3, 5, 12] {
                let mut reference = Vec::new();
                let base = toms748(
                    |x: f64| {
                        reference.push(x);
                        x.powi(power) - 2.0
                    },
                    0.0,
                    2.0,
                    &options(tolerance, limit),
                );
                for scale in [0.0625, 8.0] {
                    let mut changed = Vec::new();
                    let result = toms748(
                        |x: f64| {
                            changed.push(x / scale);
                            (x / scale).powi(power) - 2.0
                        },
                        0.0,
                        2.0 * scale,
                        &options(tolerance * scale, limit),
                    );
                    assert_eq!(
                        reference, changed,
                        "power={power}, tolerance={tolerance}, limit={limit}, scale={scale}"
                    );
                    assert_eq!(base.is_ok(), result.is_ok());
                }
            }
        }
    }
}

#[test]
fn quadratic_interpolation_has_two_newton_corrections() {
    // For x²-1 on [0,2], the secant gives 1/2. The interpolating
    // quadratic is x²-1 itself: Newton from 2 gives 5/4 then 41/40.
    let mut calls = Vec::new();
    let r = toms748(
        |x| {
            calls.push(x);
            if calls.len() == 4 {
                f64::NAN
            } else {
                x * x - 1.0
            }
        },
        0.0,
        2.0,
        &options(0.0, 2),
    );
    assert_eq!(calls.len(), 4);
    assert_eq!(calls[2], 0.5);
    assert!((calls[3] - 41.0 / 40.0).abs() <= 2.0 * f64::EPSILON);
    assert!(matches!(r, Err(Error::NonFiniteValue { .. })));
}

#[test]
fn inspect_paths() {
    for (a, b, xtol) in [
        (0.0, 2.0, 0.0),
        (-2.0, 0.0, 0.0),
        (0.0, 8.0, 0.5),
        (-8.0, 8.0, 0.0),
    ] {
        let mut calls = Vec::new();
        let r = toms748(
            |x| {
                calls.push(x);
                if calls.len() > 12 {
                    f64::NAN
                } else if x < 0.75 {
                    -1.0
                } else {
                    1.0
                }
            },
            a,
            b,
            &options(xtol, 3),
        );
        eprintln!("{a} {b} {xtol}: {calls:?} {r:?}");
    }
}
