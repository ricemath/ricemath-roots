//! Boundary regressions for solver decisions and fresh-process SIMD selection.
use ricemath_roots::batch::{batch_kernel, bisect_batch, chandrupatla_batch};
use ricemath_roots::{Error, Float, Options, Stop, chandrupatla};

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

/// Builds a command that runs this test binary again in a fresh process.
///
/// A cross run starts the test binary through the Cargo target runner (for
/// example `qemu-s390x-static -L <sysroot>`). A child that starts the binary
/// directly would go through the kernel binfmt handler, which has no sysroot,
/// so the dynamic loader of the target is not found. Use the same runner when
/// the environment names one for this architecture.
fn fresh_process_command() -> std::process::Command {
    let executable = std::env::current_exe().unwrap();
    let prefix = format!(
        "CARGO_TARGET_{}",
        std::env::consts::ARCH.to_ascii_uppercase()
    );
    let mut runners: Vec<(String, String)> = std::env::vars()
        .filter(|(key, value)| {
            key.starts_with(&prefix) && key.ends_with("_RUNNER") && !value.trim().is_empty()
        })
        .collect();
    runners.sort();
    if let Some((_, runner)) = runners.into_iter().next() {
        let mut parts = runner.split_whitespace();
        let mut command = std::process::Command::new(parts.next().unwrap());
        command.args(parts).arg(executable);
        command
    } else {
        std::process::Command::new(executable)
    }
}

#[test]
fn fresh_process_command_runs_this_binary() {
    // Given the helper that starts a fresh process, when no runner is named
    // for this architecture, then it runs the current test binary directly;
    // otherwise the current test binary is its last argument.
    let command = fresh_process_command();
    let executable = std::env::current_exe().unwrap();
    let last = command.get_args().last().map(std::path::PathBuf::from);
    assert!(
        command.get_program() == executable.as_os_str() || last.as_deref() == Some(&executable),
        "{command:?}"
    );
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
        let mut command = fresh_process_command();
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
