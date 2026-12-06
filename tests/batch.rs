//! Batch length validation, scalar kernel selection and lane equality with the scalar solvers.
mod common;

use ricemath_roots::batch::{BatchError, batch_kernel, bisect_batch, chandrupatla_batch};
use ricemath_roots::{Error, Float, Options, Root, bisect, chandrupatla};

type Outcome<T> = Result<Root<T>, Error<T>>;

/// The bits of the floats of an outcome, and the rest as text (the stop reason, the counts, the
/// kind of error).
fn same<T: Float>(r: &Outcome<T>) -> (Vec<u64>, String) {
    let bits = |v: &[T]| v.iter().map(|v| v.to_f64().to_bits()).collect::<Vec<u64>>();
    match r {
        Ok(r) => (
            bits(&[r.root, r.value, r.bracket.0, r.bracket.1]),
            format!("ok {:?} {} {}", r.stop, r.iterations, r.evaluations),
        ),
        Err(Error::NoSignChange { lo, hi, f_lo, f_hi }) => {
            (bits(&[*lo, *hi, *f_lo, *f_hi]), "no sign change".into())
        }
        Err(Error::NonFiniteValue { x, value }) => (bits(&[*x, *value]), "non-finite value".into()),
        Err(Error::InvalidInput { reason }) => (vec![], format!("invalid input: {reason}")),
        Err(Error::IterationLimit {
            best,
            bracket,
            iterations,
            evaluations,
        }) => (
            bits(&[*best, bracket.0, bracket.1]),
            format!("iteration limit {iterations} {evaluations}"),
        ),
        Err(other) => (vec![], format!("{other:?}")),
    }
}

/// Runs both batch solvers on the lanes `[a[k], b[k]]`, with `fk(k, x)` the function of lane `k`,
/// and asserts that every lane equals the scalar solver on the same bracket, bit for bit.
fn check<T: Float>(a: &[T], b: &[T], options: &Options<T>, fk: impl Fn(usize, T) -> T) {
    let batch = |first: usize, xs: &[T], vs: &mut [T]| {
        assert!(xs.len() <= 64);
        for (i, (v, &x)) in vs.iter_mut().zip(xs).enumerate() {
            *v = fk(first + i, x);
        }
    };
    let blank = Err(Error::InvalidInput { reason: "unset" });
    let mut bis = vec![blank; a.len()];
    let mut chn = vec![blank; a.len()];
    bisect_batch(batch, a, b, options, &mut bis).unwrap();
    chandrupatla_batch(batch, a, b, options, &mut chn).unwrap();
    for (k, ((got_bis, got_chn), (&lo, &hi))) in
        bis.iter().zip(&chn).zip(a.iter().zip(b)).enumerate()
    {
        let f = |x: T| fk(k, x);
        let want = same(&bisect(f, lo, hi, options));
        assert_eq!(same(got_bis), want, "bisect lane {k}");
        let want = same(&chandrupatla(f, lo, hi, options));
        assert_eq!(same(got_chn), want, "chandrupatla lane {k}");
    }
}

/// `lanes` lanes of the catalog: lane `k` is problem `k % len`, on its bracket.
fn catalog_lanes<T: Float>(lanes: usize) {
    let problems = common::catalog();
    let n = problems.len();
    let a: Vec<T> = (0..lanes).map(|k| T::from_f64(problems[k % n].a)).collect();
    let b: Vec<T> = (0..lanes).map(|k| T::from_f64(problems[k % n].b)).collect();
    let fk = |k: usize, x: T| T::from_f64(problems[k % n].f(x.to_f64()));
    check(&a, &b, &Options::<T>::default(), fk);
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
    }
}

#[test]
fn edge_lanes() {
    // Lane 0: a NaN end; 1: infinite ends; 2: a > b; 3: no sign change; 4: f = 0 at the a end;
    // 5: NaN at every point (the only NaN lane); 6: an ordinary lane; 7: a subnormal bracket.
    let ends = [
        (f64::NAN, 1.0),
        (f64::NEG_INFINITY, f64::INFINITY),
        (2.0, 1.0),
        (-1.0, 1.0),
        (1.0, 3.0),
        (0.0, 1.0),
        (0.0, 1.0),
        (5e-324, 1e-300),
    ];
    let a: Vec<f64> = ends.iter().map(|e| e.0).collect();
    let b: Vec<f64> = ends.iter().map(|e| e.1).collect();
    let f = |k: usize, x: f64| match k {
        0 => x - 0.25,
        1 => x,
        2 => x - 1.5,
        3 => x * x + 1.0,
        4 => x - 1.0,
        5 => f64::NAN,
        6 => x - 0.5,
        _ => x - 1e-310,
    };
    let mut options = Options::<f64>::default();
    check(&a, &b, &options, f);
    options.max_iter = 1;
    check(&a, &b, &options, f);
}

#[test]
fn invalid_options() {
    let mut options = Options::<f64>::default();
    options.xtol = -1.0;
    let scalar = bisect(|x: f64| x - 0.5, 0.0, 1.0, &options);
    assert!(matches!(scalar, Err(Error::InvalidInput { .. })));
    let (a, b) = (vec![0.0; 65], vec![1.0; 65]);
    check(&a, &b, &options, |_, x: f64| x - 0.5);
}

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

#[cfg(feature = "simd")]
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
    #[cfg(all(feature = "std", target_arch = "aarch64", target_feature = "neon"))]
    let expected = if std::env::var("RICEMATH_ROOTS_BATCH_KERNEL").as_deref() == Ok("scalar") {
        "scalar"
    } else {
        "aarch64 neon"
    };
    #[cfg(not(any(
        all(feature = "std", target_arch = "x86_64"),
        all(feature = "std", target_arch = "aarch64", target_feature = "neon")
    )))]
    let expected = if cfg!(all(target_arch = "x86_64", target_feature = "avx2")) {
        "x86-64-v3 avx2"
    } else {
        "scalar"
    };
    assert_eq!(batch_kernel(), expected);
}

// Given the default feature set, when a kernel is requested, then it is scalar.
#[cfg(not(feature = "simd"))]
#[test]
fn default_kernel_is_scalar() {
    assert_eq!(batch_kernel(), "scalar");
}

// Given catalog probes, when replayed as function callbacks, then O, X and P hold.
#[test]
fn catalog_probes_replay_function_values() {
    let report = common::replay::replay::<f64, _, _>(
        |case, probe, options| {
            assert_eq!(
                case.x0.is_some(),
                case.row.x0.is_some(),
                "fixture start must be preserved"
            );
            Some(bisect(
                |x| {
                    if case.problem.family.has_derivatives() {
                        probe.d2(x).0
                    } else {
                        probe.f(x)
                    }
                },
                case.a,
                case.b,
                options,
            ))
        },
        common::replay::bisection_bound,
    );
    assert_eq!(report.rows, 204);
}
