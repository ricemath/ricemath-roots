//! The batch solvers against the scalar solvers: every lane has the same bits.

#[expect(dead_code, reason = "lint standard v1 baseline: refactory clears it")]
mod common;

use ricemath_roots::batch::{BatchError, batch_kernel, bisect_batch, chandrupatla_batch};
use ricemath_roots::{Error, Float, Options, Root, bisect, chandrupatla};

type Outcome<T> = Result<Root<T>, Error<T>>;

fn bits<T: Float, const N: usize>(values: [T; N]) -> [u64; N] {
    values.map(|v| v.to_f64().to_bits())
}

/// Field by field equality, floats by their bits.
fn same<T: Float>(x: &Outcome<T>, y: &Outcome<T>) -> bool {
    match (*x, *y) {
        (Ok(p), Ok(q)) => {
            bits([p.root, p.value, p.bracket.0, p.bracket.1])
                == bits([q.root, q.value, q.bracket.0, q.bracket.1])
                && (p.iterations, p.evaluations, p.stop) == (q.iterations, q.evaluations, q.stop)
        }
        (
            Err(Error::NoSignChange { lo, hi, f_lo, f_hi }),
            Err(Error::NoSignChange {
                lo: l,
                hi: h,
                f_lo: fl,
                f_hi: fh,
            }),
        ) => bits([lo, hi, f_lo, f_hi]) == bits([l, h, fl, fh]),
        (
            Err(Error::NonFiniteValue { x, value }),
            Err(Error::NonFiniteValue { x: u, value: v }),
        ) => bits([x, value]) == bits([u, v]),
        (Err(Error::InvalidInput { reason }), Err(Error::InvalidInput { reason: other })) => {
            reason == other
        }
        (
            Err(Error::IterationLimit {
                best,
                bracket,
                iterations,
                evaluations,
            }),
            Err(Error::IterationLimit {
                best: b,
                bracket: br,
                iterations: i,
                evaluations: e,
            }),
        ) => {
            bits([best, bracket.0, bracket.1]) == bits([b, br.0, br.1])
                && (iterations, evaluations) == (i, e)
        }
        _ => false,
    }
}

/// Runs both batch solvers and compares every lane with its scalar solver.
fn check<T: Float>(g: impl Fn(usize, T) -> T, a: &[T], b: &[T], options: &Options<T>) {
    let fill = |first: usize, xs: &[T], values: &mut [T]| {
        assert!(xs.len() <= ricemath_roots::batch::BATCH_CHUNK);
        assert_eq!(xs.len(), values.len());
        for (i, (x, value)) in xs.iter().zip(values).enumerate() {
            *value = g(first + i, *x);
        }
    };
    let unset: Outcome<T> = Err(Error::InvalidInput { reason: "unset" });
    let mut by_bisect = vec![unset; a.len()];
    let mut by_chandrupatla = vec![unset; a.len()];
    assert_eq!(bisect_batch(fill, a, b, options, &mut by_bisect), Ok(()));
    assert_eq!(
        chandrupatla_batch(fill, a, b, options, &mut by_chandrupatla),
        Ok(())
    );
    for (k, (&lo, &hi)) in a.iter().zip(b).enumerate() {
        let want = bisect(|x| g(k, x), lo, hi, options);
        assert!(
            same(&by_bisect[k], &want),
            "bisect lane {k}: {:?} != {want:?}",
            by_bisect[k]
        );
        let want = chandrupatla(|x| g(k, x), lo, hi, options);
        assert!(
            same(&by_chandrupatla[k], &want),
            "chandrupatla lane {k}: {:?} != {want:?}",
            by_chandrupatla[k]
        );
    }
}

/// `lanes` catalog problems (repeated as needed), f32 evaluated as the fixture replay does.
fn catalog_lanes<T: Float>(lanes: usize) {
    let problems = common::catalog();
    let of = |k: usize| &problems[k % problems.len()];
    let a: Vec<T> = (0..lanes).map(|k| T::from_f64(of(k).a)).collect();
    let b: Vec<T> = (0..lanes).map(|k| T::from_f64(of(k).b)).collect();
    check(
        |k, x: T| T::from_f64(of(k).f(x.to_f64())),
        &a,
        &b,
        &Options::default(),
    );
}

#[test]
fn catalog_lanes_equal_scalar_f64() {
    catalog_lanes::<f64>(common::catalog().len());
}

#[test]
fn catalog_lanes_equal_scalar_f32() {
    catalog_lanes::<f32>(common::catalog().len());
}

#[test]
fn chunk_edges() {
    for lanes in [0, 1, 63, 64, 65, 200] {
        catalog_lanes::<f64>(lanes);
        catalog_lanes::<f32>(lanes);
    }
}

type Lane = (fn(f64) -> f64, f64, f64);

fn edges() -> Vec<Lane> {
    let tiny = f64::from_bits;
    vec![
        (|x| x - 0.3, f64::NAN, 1.0),
        (|x| x - 0.3, 0.0, f64::INFINITY),
        (|x| x - 0.3, f64::NEG_INFINITY, 1.0),
        (|x| x - 0.3, 1.0, 0.0),
        (|x| x * x + 1.0, -1.0, 1.0),
        (|x| x, 0.0, 1.0),
        (|x| x - 1.0, 0.0, 1.0),
        (|x| x - 2.0, 0.0, 4.0),
        (
            |x| {
                if x.to_bits() == 0.5_f64.to_bits() {
                    f64::NAN
                } else {
                    x - 0.3
                }
            },
            0.0,
            1.0,
        ),
        (|_| f64::NAN, 0.0, 1.0),
        (|x| 1.0 / (x - 1.0), 0.0, 1.0),
        (|x| x - f64::from_bits(4), tiny(1), tiny(9)),
        (|x| x - 0.3, -f64::MAX, f64::MAX),
        (|x| x * x * x - 2.0 * x - 5.0, 2.0, 3.0),
    ]
}

#[test]
fn edge_lanes() {
    let lanes = edges();
    let a: Vec<f64> = lanes.iter().map(|l| l.1).collect();
    let b: Vec<f64> = lanes.iter().map(|l| l.2).collect();
    let mut short = Options::<f64>::default();
    short.max_iter = 1;
    let mut exact = Options::<f64>::default();
    (exact.xtol, exact.rtol, exact.max_iter) = (0.0, 0.0, 2000);
    for options in [Options::default(), short, exact] {
        check(|k, x| (lanes[k].0)(x), &a, &b, &options);
    }
}

#[test]
fn invalid_options() {
    let mut options = Options::<f64>::default();
    options.xtol = -1.0;
    check(|_, x| x - 0.3, &[0.0; 65], &[1.0; 65], &options);
}

#[test]
fn length_mismatch() {
    let options = Options::<f64>::default();
    for (a, b, n) in [(3, 2, 2), (2, 3, 2), (2, 2, 3)] {
        let mut out = vec![Err(Error::InvalidInput { reason: "unset" }); n];
        let (a_ends, b_ends) = (vec![0.0; a], vec![1.0; b]);
        let never = |_: usize, _: &[f64], _: &mut [f64]| panic!("f was called");
        let want = Err(BatchError::LengthMismatch { a, b, out: n });
        assert_eq!(
            bisect_batch(never, &a_ends, &b_ends, &options, &mut out),
            want
        );
        assert_eq!(
            chandrupatla_batch(never, &a_ends, &b_ends, &options, &mut out),
            want
        );
    }
    let error = BatchError::LengthMismatch { a: 3, b: 2, out: 1 };
    let error: &dyn core::error::Error = &error;
    assert_eq!(
        error.to_string(),
        "batch lengths differ: a has 3, b has 2, out has 1"
    );
}

#[test]
fn kernel_name() {
    assert_eq!(batch_kernel(), "scalar");
}
