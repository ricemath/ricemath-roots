//! Boundary regressions for solver decisions and fresh-process SIMD selection.
use ricemath_roots::batch::{batch_kernel, bisect_batch, chandrupatla_batch};
use ricemath_roots::{Error, Float, Options, Stop, brent, chandrupatla, halley, newton};

#[test]
fn brent_preserves_the_high_endpoint_on_equal_residuals() {
    // Given equal endpoint residuals and an exactly reached width tolerance,
    // when Brent stops before stepping, then the high endpoint wins the tie.
    let mut o = Options::<f64>::default();
    o.xtol = 2.0;
    o.rtol = 0.0;
    for (a, b) in [(0.0, 2.0), (2.0, 0.0)] {
        let r = brent(|x| x - 1.0, a, b, &o).unwrap();
        assert_eq!(r.root.to_bits(), 2.0_f64.to_bits());
        assert_eq!(r.value.to_bits(), 1.0_f64.to_bits());
        assert_eq!(r.stop, Stop::Tolerance);
        assert_eq!((r.iterations, r.evaluations), (0, 2));
    }
}

#[test]
fn batch_adjacency_stops_for_both_midpoint_rounding_directions() {
    // Given adjacent ends with even and odd low significands and zero tolerances,
    // when either batch solver runs, then no interior evaluation is possible.
    let mut o = Options::<f64>::default();
    o.xtol = 0.0;
    o.rtol = 0.0;
    for lo in [1.0_f64, Float::next_up(1.0_f64)] {
        let hi = Float::next_up(lo);
        for interpolate in [false, true] {
            let mut calls = Vec::new();
            let f = |_: usize, xs: &[f64], values: &mut [f64]| {
                for (&x, value) in xs.iter().zip(values) {
                    calls.push(x.to_bits());
                    *value = if x.to_bits() == lo.to_bits() {
                        -1.0
                    } else {
                        1.0
                    };
                }
            };
            let mut out = [Err(Error::InvalidInput { reason: "unset" })];
            if interpolate {
                chandrupatla_batch(f, &[lo], &[hi], &o, &mut out).unwrap();
            } else {
                bisect_batch(f, &[lo], &[hi], &o, &mut out).unwrap();
            }
            let r = out.into_iter().next().unwrap().unwrap();
            assert_eq!(r.stop, Stop::NoProgress);
            assert_eq!((r.iterations, r.evaluations), (0, 2));
            assert_eq!(calls, [lo.to_bits(), hi.to_bits()]);
        }
    }
}

#[test]
fn kernel_selection_obeys_override_in_a_fresh_process() {
    // Given each override in a fresh process, when dispatch initializes,
    // then only the exact value "scalar" disables supported SIMD.
    const CHILD: &str = "RICEMATH_ROOTS_MUTANTS_7_CHILD";
    if std::env::var_os(CHILD).is_some() {
        let mut expected = "scalar";
        if cfg!(feature = "simd") {
            #[cfg(all(feature = "std", target_arch = "x86_64"))]
            if std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma") {
                expected = "x86-64-v3 avx2";
            }
            #[cfg(all(feature = "std", target_arch = "aarch64", target_feature = "neon"))]
            {
                expected = "aarch64 neon";
            }
            #[cfg(not(feature = "std"))]
            if cfg!(all(target_arch = "x86_64", target_feature = "avx2")) {
                expected = "x86-64-v3 avx2";
            }
            #[cfg(feature = "std")]
            if std::env::var("RICEMATH_ROOTS_BATCH_KERNEL").as_deref() == Ok("scalar") {
                expected = "scalar";
            }
        }
        assert_eq!(batch_kernel(), expected);
        return;
    }
    for value in [None, Some("scalar"), Some("SCALAR")] {
        let mut command = std::process::Command::new(std::env::current_exe().unwrap());
        command.args([
            "--exact",
            "kernel_selection_obeys_override_in_a_fresh_process",
        ]);
        command.env(CHILD, "1");
        if let Some(value) = value {
            command.env("RICEMATH_ROOTS_BATCH_KERNEL", value);
        } else {
            command.env_remove("RICEMATH_ROOTS_BATCH_KERNEL");
        }
        let output = command.output().unwrap();
        assert!(output.status.success(), "{value:?}: {output:?}");
    }
    // Given QEMU when available, each partial CPU feature set must select scalar.
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    for cpu in ["Haswell,-fma", "Haswell,-avx2"] {
        let output = std::process::Command::new("qemu-x86_64")
            .args(["-cpu", cpu])
            .arg(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "kernel_selection_obeys_override_in_a_fresh_process",
            ])
            .env(CHILD, "1")
            .env_remove("RICEMATH_ROOTS_BATCH_KERNEL")
            .output();
        match output {
            Ok(output) => assert!(output.status.success(), "{cpu}: {output:?}"),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => break,
            Err(error) => panic!("QEMU dispatch check: {error}"),
        }
    }
}

#[test]
fn chandrupatla_clamps_interpolation_to_the_tolerance_margin() {
    // Given endpoint values -1/4 and 1, and midpoint value 1/2,
    // inverse interpolation would probe 8/15 after the midpoint 2.
    // When xtol=3/2, then the margin clamps that probe to the exact zero 3/4.
    let mut o = Options::<f64>::default();
    o.xtol = 1.5;
    o.rtol = 0.0;
    let f = |x: f64| {
        if x <= 0.75 {
            (x - 0.75) / 3.0
        } else if x <= 2.0 {
            (x - 0.75) * 0.4
        } else {
            x * 0.25
        }
    };
    let mut probes = Vec::new();
    let r = chandrupatla(
        |x| {
            probes.push(x);
            f(x)
        },
        0.0,
        4.0,
        &o,
    )
    .unwrap();
    assert_eq!(probes, [0.0, 4.0, 2.0, 0.75]);
    assert_eq!(r.root.to_bits(), 0.75_f64.to_bits());
    assert_eq!(r.stop, Stop::ExactZero);
    assert_eq!((r.iterations, r.evaluations), (2, 4));
    // Nine lanes exercise full SIMD vectors and a tail when SIMD is selected.
    let mut out = [Err(Error::InvalidInput { reason: "unset" }); 9];
    chandrupatla_batch(
        |_, xs, values| {
            for (&x, v) in xs.iter().zip(values) {
                *v = f(x);
            }
        },
        &[0.0; 9],
        &[4.0; 9],
        &o,
        &mut out,
    )
    .unwrap();
    for lane in out {
        let got = lane.unwrap();
        assert_eq!(got.root.to_bits(), 0.75_f64.to_bits());
        assert_eq!(got.stop, Stop::ExactZero);
        assert_eq!((got.iterations, got.evaluations), (2, 4));
    }
}

#[test]
fn unusable_derivatives_bisect_before_the_next_evaluation() {
    // Given unusable derivatives at the start 1/2 on [0,4],
    // when the candidate is rejected, then the next probe bisects [1/2,4] at 9/4.
    let o = Options::<f64>::default();
    for d1 in [0.0, -0.0, f64::INFINITY, f64::NEG_INFINITY, f64::NAN, 1.0] {
        for d2 in [0.0, f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
            if d1.is_finite() && d1 != 0.0 && d2.is_finite() {
                continue;
            }
            let mut probes = Vec::new();
            let r = halley(
                |x| {
                    probes.push(x);
                    (x - 2.25, d1, d2)
                },
                0.0,
                4.0,
                0.5,
                &o,
            )
            .unwrap();
            assert_eq!(probes, [0.0, 4.0, 0.5, 2.25]);
            assert_eq!(r.root.to_bits(), 2.25_f64.to_bits());
            assert_eq!(r.stop, Stop::ExactZero);
            assert_eq!((r.iterations, r.evaluations), (2, 4));
        }
        if !d1.is_finite() || d1 == 0.0 {
            let mut probes = Vec::new();
            let r = newton(
                |x| {
                    probes.push(x);
                    (x - 2.25, d1)
                },
                0.0,
                4.0,
                0.5,
                &o,
            )
            .unwrap();
            assert_eq!(probes, [0.0, 4.0, 0.5, 2.25]);
            assert_eq!(r.stop, Stop::ExactZero);
            assert_eq!((r.iterations, r.evaluations), (2, 4));
        }
    }
}

#[test]
fn an_underflowed_interpolation_fraction_uses_the_midpoint() {
    // Given residuals -1, 1 and the least positive subnormal at midpoint 2,
    // both terms of the inverse fraction round to zero (a half-subnormal).
    // When that fraction is rejected, then the next callback sees midpoint 1.
    let mut o = Options::<f64>::default();
    o.xtol = 0.0;
    o.rtol = 0.0;
    let mut probes = Vec::new();
    let mut out = [Err(Error::InvalidInput { reason: "unset" })];
    chandrupatla_batch(
        |_, xs, values| {
            for (&x, value) in xs.iter().zip(values) {
                probes.push(x.to_bits());
                *value = if x.to_bits() == 0.0_f64.to_bits() {
                    -1.0
                } else if x.to_bits() == 4.0_f64.to_bits() {
                    1.0
                } else if x.to_bits() == 2.0_f64.to_bits() {
                    f64::from_bits(1)
                } else {
                    f64::NAN
                };
            }
        },
        &[0.0],
        &[4.0],
        &o,
        &mut out,
    )
    .unwrap();
    assert_eq!(probes, [0.0_f64, 4.0, 2.0, 1.0].map(f64::to_bits));
    let result = out.into_iter().next().unwrap();
    assert!(matches!(result, Err(Error::NonFiniteValue { x, value })
        if x.to_bits() == 1.0_f64.to_bits() && value.is_nan()));
}

#[test]
fn brent_acceptance_limit_preserves_the_following_bisection() {
    // Given inverse interpolation exactly at the acceptance limit,
    // when that proposal is refused, then the following evaluation halves the bracket again.
    let expected = [0.0, 4.0, 1.5, 2.75, 3.375, 3.6875];
    let values = [-3.0, 5.0, -2.5, -1.0, -0.375, f64::NAN];
    let mut probes = Vec::new();
    let result = brent(
        |x: f64| {
            probes.push(x);
            values[probes.len() - 1]
        },
        0.0,
        4.0,
        &Options::default(),
    );
    assert_eq!(probes.len(), expected.len());
    for (got, want) in probes.into_iter().zip(expected) {
        assert!((got - want).abs() <= 4.0 * f64::EPSILON);
    }
    assert!(matches!(result, Err(Error::NonFiniteValue { .. })));
}

#[test]
fn brent_equal_residuals_keep_bisection_history() {
    // Given equal residuals at [0,4] followed by a smaller positive residual at 2,
    // when the midpoint is retained, then another bisection probes 1.
    let mut probes = Vec::new();
    let result = brent(
        |x: f64| {
            probes.push(x);
            match probes.len() {
                1 => -1.0,
                2 => 1.0,
                3 => 0.5,
                _ => f64::NAN,
            }
        },
        0.0,
        4.0,
        &Options::default(),
    );
    assert_eq!(probes, [0.0, 4.0, 2.0, 1.0]);
    assert!(matches!(result, Err(Error::NonFiniteValue { x: 1.0, .. })));
}
