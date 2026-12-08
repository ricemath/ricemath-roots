//! Public regression tests for the batch finish step and the kernel selection.
use ricemath_roots::batch::{batch_kernel, bisect_batch, chandrupatla_batch};
use ricemath_roots::{Error, Options, Root, Stop};

fn adjacent_bracket_stop(chandrupatla: bool) -> Root<f64> {
    // Given a bracket of two adjacent floats around the zero of a shifted line, with zero tolerances.
    let lo = 1.0_f64;
    let hi = lo.next_up();
    let mut o = Options::<f64>::default();
    o.xtol = 0.0;
    o.rtol = 0.0;
    let f = |_: usize, x: &[f64], v: &mut [f64]| {
        for (v, x) in v.iter_mut().zip(x) {
            *v = (x - 1.0) - 1.1e-16;
        }
    };
    let mut out = [Err(Error::InvalidInput { reason: "unset" })];
    if chandrupatla {
        chandrupatla_batch(f, &[lo], &[hi], &o, &mut out).unwrap();
    } else {
        bisect_batch(f, &[lo], &[hi], &o, &mut out).unwrap();
    }
    out[0].unwrap()
}

#[test]
fn adjacent_floats_end_a_batch_lane_with_no_progress() {
    // When the lane runs, then it stops at once with NoProgress and only the two end evaluations.
    for chandrupatla in [false, true] {
        let r = adjacent_bracket_stop(chandrupatla);
        assert_eq!(r.stop, Stop::NoProgress);
        assert_eq!((r.iterations, r.evaluations), (0, 2));
        assert_eq!(r.bracket, (1.0, 1.0_f64.next_up()));
    }
}

#[test]
fn kernel_name_follows_the_detected_cpu_features() {
    // Given the feature, machine and environment, then the kernel matches dispatch.
    #[cfg(all(feature = "simd", target_arch = "x86_64", feature = "std"))]
    let expected = {
        let scalar = std::env::var("RICEMATH_ROOTS_BATCH_KERNEL").as_deref() == Ok("scalar");
        let cpu = std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma");
        if cpu && !scalar {
            "x86-64-v3 avx2"
        } else {
            "scalar"
        }
    };
    #[cfg(all(
        feature = "simd",
        target_arch = "aarch64",
        target_feature = "neon",
        feature = "std"
    ))]
    let expected = if std::env::var("RICEMATH_ROOTS_BATCH_KERNEL").as_deref() == Ok("scalar") {
        "scalar"
    } else {
        "aarch64 neon"
    };
    #[cfg(not(feature = "simd"))]
    let expected = "scalar";
    #[cfg(all(
        feature = "simd",
        not(any(
            all(target_arch = "x86_64", feature = "std"),
            all(target_arch = "aarch64", target_feature = "neon", feature = "std")
        ))
    ))]
    let expected = if cfg!(all(target_arch = "x86_64", target_feature = "avx2")) {
        "x86-64-v3 avx2"
    } else {
        "scalar"
    };
    assert_eq!(batch_kernel(), expected);
}
