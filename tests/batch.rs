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
    assert_eq!(batch_kernel(), "scalar");
}
