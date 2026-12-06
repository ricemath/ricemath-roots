//! Boundary regressions for solver decisions and fresh-process SIMD selection.
use ricemath_roots::batch::{batch_kernel, bisect_batch, chandrupatla_batch};
use ricemath_roots::{Error, Float, Options, Stop, brent, chandrupatla, halley, newton};

#[test]
fn brent_preserves_the_high_endpoint_on_equal_residuals() {
    // Given equal endpoint residuals and an exactly reached width tolerance,
    // when Brent stops before stepping, then the high endpoint wins the tie.
    let o = Options { xtol: 2.0, rtol: 0.0, ..Options::default() };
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
    let o = Options { xtol: 0.0, rtol: 0.0, ..Options::default() };
    for lo in [1.0_f64, Float::next_up(1.0_f64)] {
        let hi = Float::next_up(lo);
        for interpolate in [false, true] {
            let mut calls = Vec::new();
            let f = |_: usize, xs: &[f64], values: &mut [f64]| {
                for (&x, value) in xs.iter().zip(values) {
                    calls.push(x.to_bits());
                    *value = if x.to_bits() == lo.to_bits() { -1.0 } else { 1.0 };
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
            { expected = "aarch64 neon"; }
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
        command.args(["--exact", "kernel_selection_obeys_override_in_a_fresh_process"]);
        command.env(CHILD, "1");
        if let Some(value) = value {
            command.env("RICEMATH_ROOTS_BATCH_KERNEL", value);
        } else {
            command.env_remove("RICEMATH_ROOTS_BATCH_KERNEL");
        }
        let output = command.output().unwrap();
        assert!(output.status.success(), "{value:?}: {output:?}");
    }
}
