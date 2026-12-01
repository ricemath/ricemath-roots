//! The batch solvers against the scalar solvers: every lane has the same bits.

#[expect(dead_code, reason = "lint standard v1 baseline: refactory clears it")]
mod common;

use ricemath_roots::batch::{BatchError, batch_kernel, bisect_batch, chandrupatla_batch};
use ricemath_roots::{Error, Float, Options, Root, bisect, chandrupatla};

/// Every field of an outcome: the floats by their bits, then the rest as text.
fn same<T: Float>(x: Result<Root<T>, Error<T>>) -> (Vec<u64>, String) {
    let z = T::ZERO;
    let (floats, rest) = match x {
        Ok(r) => (
            [r.root, r.value, r.bracket.0, r.bracket.1],
            format!("{} {} {:?}", r.iterations, r.evaluations, r.stop),
        ),
        Err(Error::NoSignChange { lo, hi, f_lo, f_hi }) => ([lo, hi, f_lo, f_hi], "sign".into()),
        Err(Error::NonFiniteValue { x, value }) => ([x, value, z, z], "finite".into()),
        Err(Error::IterationLimit {
            best,
            bracket,
            iterations,
            evaluations,
        }) => (
            [best, bracket.0, bracket.1, z],
            format!("limit {iterations} {evaluations}"),
        ),
        Err(other) => ([z; 4], format!("{other:?}")),
    };
    (floats.map(|v| v.to_f64().to_bits()).to_vec(), rest)
}

/// Runs both batch solvers and compares every lane with its scalar solver.
fn check<T: Float>(g: impl Fn(usize, T) -> T, a: &[T], b: &[T], options: &Options<T>) {
    let fill = |first: usize, xs: &[T], values: &mut [T]| {
        assert!(xs.len() <= 64 && xs.len() == values.len());
        for (i, (x, value)) in xs.iter().zip(values).enumerate() {
            *value = g(first + i, *x);
        }
    };
    let mut halves = vec![Err(Error::InvalidInput { reason: "unset" }); a.len()];
    let mut others = halves.clone();
    assert_eq!(bisect_batch(fill, a, b, options, &mut halves), Ok(()));
    assert_eq!(chandrupatla_batch(fill, a, b, options, &mut others), Ok(()));
    let lanes = a.iter().zip(b).zip(halves.iter().zip(&others));
    for (k, ((&lo, &hi), (&half, &other))) in lanes.enumerate() {
        let want = [
            bisect(|x| g(k, x), lo, hi, options),
            chandrupatla(|x| g(k, x), lo, hi, options),
        ];
        assert_eq!([same(half), same(other)], want.map(same), "lane {k}");
    }
}

/// `lanes` catalog problems (repeated as needed), f32 evaluated as the fixture replay does.
fn catalog_lanes<T: Float>(lanes: usize) {
    let problems = common::catalog();
    let of: Vec<_> = problems.iter().cycle().take(lanes).collect();
    let a: Vec<T> = of.iter().map(|p| T::from_f64(p.a)).collect();
    let b: Vec<T> = of.iter().map(|p| T::from_f64(p.b)).collect();
    let g = |k: usize, x: T| T::from_f64(of[k].f(x.to_f64()));
    check(g, &a, &b, &Options::default());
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

#[test]
fn edge_lanes() {
    type Lane = (fn(f64) -> f64, f64, f64);
    let line: fn(f64) -> f64 = |x| x - 0.3;
    // NaN around the first midpoint, in one lane only.
    let nan: fn(f64) -> f64 = |x| (x - 0.3) / f64::from(u8::from((x - 0.5).abs() > 0.1));
    let tiny = f64::from_bits;
    let lanes: [Lane; 12] = [
        (line, f64::NAN, 1.0),
        (line, 0.0, f64::INFINITY),
        (line, f64::NEG_INFINITY, 1.0),
        (line, 1.0, 0.0),
        (line, -f64::MAX, f64::MAX),
        (|x| x * x + 1.0, -1.0, 1.0),
        (|x| x, 0.0, 1.0),
        (|x| x - 1.0, 0.0, 1.0),
        (|x| x - 2.0, 0.0, 4.0),
        (nan, 0.0, 1.0),
        (|x| 1.0 / (x - 1.0), 0.0, 3.0),
        (|x| x - f64::from_bits(4), tiny(1), tiny(9)),
    ];
    let (a, b) = (lanes.map(|l| l.1), lanes.map(|l| l.2));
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
