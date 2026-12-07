//! Tests of `attach_derivative`: expected derivatives come from independent formulas.
use num_core::Dual;
use ricemath_roots::{Float, Options, Scalar, brent, implicit::attach_derivative};

fn tight<T: Float>() -> Options<T> {
    let mut o = Options::default();
    o.xtol = T::ZERO;
    o.rtol = T::EPSILON * T::from_f64(4.0);
    o.max_iter = 500;
    o
}

fn rel_close<T: Float>(got: T, want: T, bound: f64) -> bool {
    ((got - want).abs() / want.abs()).to_f64() <= bound
}

macro_rules! each_type {
    ($t:ty, $bound:expr) => {{
        type T = $t;
        let bound: f64 = $bound;
        let o = tight::<T>();
        for pv in [0.5, 2.0, 4.0, 9.0, 30.0].map(T::from_f64) {
            let p = Dual::<T, 1>::variable(pv, 0).unwrap();
            // x^2 - p = 0
            let r = brent(|x: T| x * x - pv, T::ZERO, T::from_f64(100.0), &o)
                .unwrap()
                .root;
            let c = Dual::<T, 1>::constant(r);
            let res = c * c - p;
            assert!(res.value().abs().to_f64() <= bound * pv.to_f64());
            let d = attach_derivative(r, res, T::from_f64(2.0) * r).unwrap();
            assert_eq!(d.value().to_bits_u64(), r.to_bits_u64());
            assert!(rel_close(
                d.parts()[0],
                T::ONE / (T::from_f64(2.0) * r),
                bound
            ));
            // exp(x) - p = 0
            let r = brent(
                |x: T| x.exp() - pv,
                T::from_f64(-5.0),
                T::from_f64(10.0),
                &o,
            )
            .unwrap()
            .root;
            let res = Dual::<T, 1>::constant(r.exp()) - p;
            assert!(res.value().abs().to_f64() <= bound * pv.to_f64());
            let d = attach_derivative(r, res, r.exp()).unwrap();
            assert!(rel_close(d.parts()[0], T::ONE / pv, bound));
            // x^3 - p = 0
            let r = brent(|x: T| x * x * x - pv, T::ZERO, T::from_f64(10.0), &o)
                .unwrap()
                .root;
            let c = Dual::<T, 1>::constant(r);
            let res = c * c * c - p;
            assert!(res.value().abs().to_f64() <= bound * pv.to_f64());
            let d = attach_derivative(r, res, T::from_f64(3.0) * r * r).unwrap();
            assert!(rel_close(
                d.parts()[0],
                T::ONE / (T::from_f64(3.0) * r * r),
                bound
            ));
        }
    }};
}

#[test]
fn derivatives_follow_the_solved_equation() {
    each_type!(f64, 1e-12);
    each_type!(f32, 1e-5);
}

#[test]
fn multiple_parameter_derivatives_keep_independent_parts() {
    // f(x, a, b, c) = a x^2 - b with c inactive. Root x = sqrt(b / a) at a = 2, b = 8: x = 2.
    let a = Dual::<f64, 3>::variable(2.0, 0).unwrap();
    let b = Dual::<f64, 3>::variable(8.0, 1).unwrap();
    let x = Dual::<f64, 3>::constant(2.0);
    let res = a * x * x - b;
    assert_eq!(res.value(), 0.0);
    let d = attach_derivative(2.0, res, 2.0 * 2.0 * 2.0).unwrap();
    // dx/da = -x^2 / (2 a x) = -1/2 ; dx/db = 1/(2 a x) = 1/8; inactive part is zero.
    assert_eq!(d.parts(), &[-0.5, 0.125, 0.0]);
}

#[test]
fn invalid_solutions_return_none() {
    let ok = Dual::<f64, 1>::new(0.0, [1.0]);
    assert!(attach_derivative(1.0, ok, 0.0).is_none());
    assert!(attach_derivative(1.0, ok, -0.0).is_none());
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(attach_derivative(bad, ok, 1.0).is_none());
        assert!(attach_derivative(1.0, ok, bad).is_none());
        assert!(attach_derivative(1.0, Dual::new(bad, [1.0]), 1.0).is_none());
    }
    assert!(attach_derivative(1.0_f32, Dual::<f32, 1>::new(f32::NAN, [1.0]), 1.0).is_none());
}

#[test]
fn undefined_parameter_derivatives_are_not_hidden() {
    let res = Dual::<f64, 3>::new(0.0, [f64::NAN, f64::INFINITY, 0.0]);
    let d = attach_derivative(1.0, res, 2.0).unwrap();
    assert!(d.parts()[0].is_nan());
    assert!(d.parts()[1].is_infinite() && d.parts()[1] < 0.0);
    assert_eq!(d.parts()[2], 0.0);
    assert_eq!(d.value(), 1.0);
}
