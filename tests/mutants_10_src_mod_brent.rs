//! Tests for mutants not caught before in brent, chandrupatla, batch and simd.
use ricemath_roots::batch::{bisect_batch, chandrupatla_batch};
use ricemath_roots::{Options, Root, Stop, brent, chandrupatla};

/// -1 on the negative-signed side of zero, +1 on the positive-signed side.
fn sign_step(x: f64) -> f64 {
    if x.is_sign_negative() { -1.0 } else { 1.0 }
}

fn bracket_bits(root: &Root<f64>) -> (u64, u64) {
    (root.bracket.0.to_bits(), root.bracket.1.to_bits())
}

const SIGNED_ZEROS: (u64, u64) = (0x8000_0000_0000_0000, 0);

#[test]
fn brent_signed_zero_bracket_keeps_negative_zero_low() {
    // Given a sign change between -0 and +0, when brent solves it,
    // then the reported bracket is (-0, +0) in that order of bits.
    for (a, b) in [(-0.0, 0.0), (0.0, -0.0)] {
        let r = brent(sign_step, a, b, &Options::default()).unwrap();
        assert_eq!(r.stop, Stop::Tolerance);
        assert_eq!(bracket_bits(&r), SIGNED_ZEROS);
        assert_eq!((r.iterations, r.evaluations), (0, 2));
    }
}

#[test]
fn chandrupatla_signed_zero_bracket_keeps_negative_zero_low() {
    // Given a sign change between -0 and +0, when chandrupatla solves it,
    // then the reported bracket is (-0, +0) in that order of bits.
    for (a, b) in [(-0.0, 0.0), (0.0, -0.0)] {
        let r = chandrupatla(sign_step, a, b, &Options::default()).unwrap();
        assert_eq!(r.stop, Stop::Tolerance);
        assert_eq!(bracket_bits(&r), SIGNED_ZEROS);
        assert_eq!((r.iterations, r.evaluations), (0, 2));
    }
}

#[test]
fn batch_signed_zero_brackets_match_the_scalar_solvers() {
    // Given lanes that bracket the sign change between -0 and +0 in both orders,
    // when the batch solvers run, then each bracket is (-0, +0) as in the scalar solvers.
    let lo = [-0.0, 0.0];
    let hi = [0.0, -0.0];
    let f = |_: usize, x: &[f64], out: &mut [f64]| {
        for (o, &x) in out.iter_mut().zip(x) {
            *o = sign_step(x);
        }
    };
    let options = Options::default();
    let mut out = [Err(ricemath_roots::Error::InvalidInput { reason: "" }); 2];
    chandrupatla_batch(f, &lo, &hi, &options, &mut out).unwrap();
    for r in &out {
        let r = r.as_ref().unwrap();
        assert_eq!(r.stop, Stop::Tolerance);
        assert_eq!(bracket_bits(r), SIGNED_ZEROS);
    }
    let mut out = [Err(ricemath_roots::Error::InvalidInput { reason: "" }); 2];
    bisect_batch(f, &lo, &hi, &options, &mut out).unwrap();
    for r in &out {
        assert_eq!(bracket_bits(r.as_ref().unwrap()), SIGNED_ZEROS);
    }
}

/// Child process marker: the parent test runs this binary again with it set.
#[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
const CHILD: &str = "RICEMATH_ROOTS_MUTANTS_10_CHILD";

#[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
#[test]
fn kernel_name_child() {
    // Runs only in a child process, where the kernel selection is fresh.
    let Ok(want) = std::env::var(CHILD) else {
        return;
    };
    let avx2 = std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma");
    let expected = match want.as_str() {
        "auto" if avx2 => "x86-64-v3 avx2",
        _ => "scalar",
    };
    assert_eq!(ricemath_roots::batch::batch_kernel(), expected);
}

#[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
#[test]
fn kernel_name_follows_the_environment_and_the_cpu() {
    // Given a fresh process with the selection variable unset or set to scalar,
    // when the kernel name is read, then it names the detected kernel or scalar.
    let exe = std::env::current_exe().unwrap();
    for (want, var) in [("auto", None), ("scalar", Some("scalar"))] {
        let mut cmd = std::process::Command::new(&exe);
        cmd.args(["--exact", "kernel_name_child", "--test-threads=1"])
            .env(CHILD, want);
        match var {
            Some(v) => cmd.env("RICEMATH_ROOTS_BATCH_KERNEL", v),
            None => cmd.env_remove("RICEMATH_ROOTS_BATCH_KERNEL"),
        };
        let status = cmd.status().unwrap();
        assert!(status.success(), "child with selection {want} failed");
    }
}
