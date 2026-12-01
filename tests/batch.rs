//! Batch length validation and scalar kernel selection.

use ricemath_roots::batch::{BatchError, batch_kernel, bisect_batch, chandrupatla_batch};
use ricemath_roots::{Error, Options};

#[test]
fn length_mismatch() {
    let options = Options::<f64>::default();
    for (a, b, out) in [(3, 2, 2), (2, 3, 2), (2, 2, 3)] {
        let mut results = vec![Err(Error::InvalidInput { reason: "unset" }); out];
        let (lo, hi) = (vec![0.0; a], vec![1.0; b]);
        let never = |_: usize, _: &[f64], _: &mut [f64]| panic!("f was called");
        let want = Err(BatchError::LengthMismatch { a, b, out });
        assert_eq!(bisect_batch(never, &lo, &hi, &options, &mut results), want);
        let got = chandrupatla_batch(never, &lo, &hi, &options, &mut results);
        assert_eq!(got, want);
        let text = format!("batch lengths differ: a {a}, b {b}, out {out}");
        assert_eq!(want.map_err(|e| e.to_string()), Err(text));
    }
}

#[test]
fn kernel_name() {
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    let expected = if std::env::var("RICEMATH_ROOTS_BATCH_KERNEL").as_deref() != Ok("scalar")
        && std::is_x86_feature_detected!("avx2")
        && std::is_x86_feature_detected!("fma")
    {
        "x86-64-v3 avx2"
    } else {
        "scalar"
    };
    #[cfg(not(all(feature = "std", target_arch = "x86_64")))]
    let expected = if cfg!(all(target_arch = "x86_64", target_feature = "avx2")) {
        "x86-64-v3 avx2"
    } else {
        "scalar"
    };
    assert_eq!(batch_kernel(), expected);
}
