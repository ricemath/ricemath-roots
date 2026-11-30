//! Public Brent regression tests for interpolation and boundary decisions.
use ricemath_roots::{Error, Options, Stop, brent::brent};

#[test]
fn secant_finds_an_exact_affine_root_in_one_step() {
    // Given an affine function, when interpolation is allowed, then its zero needs one step.
    for (a, b, zero) in [(0.0, 4.0, 1.0), (-4.0, 0.0, -1.0), (2.0, 10.0, 4.0)] {
        for scale in [1.0, -1.0, 0.125, 1024.0] {
            let r = brent(|x| scale * (x - zero), a, b, &Options::default()).unwrap();
            assert_eq!(r.root, zero);
            assert_eq!(r.value, 0.0);
            assert_eq!(r.stop, Stop::ExactZero);
            assert_eq!((r.iterations, r.evaluations), (1, 3));
        }
    }
}

#[test]
fn equal_endpoint_residuals_keep_the_upper_estimate() {
    // Given a width exactly at tolerance and equal residuals, then no swap or step occurs.
    let mut o = Options::<f64>::default();
    o.xtol = 2.0;
    o.rtol = 0.0;
    let r = brent(|x| x - 1.0, 0.0, 2.0, &o).unwrap();
    assert_eq!((r.root, r.value, r.bracket), (2.0, 1.0, (0.0, 2.0)));
    assert_eq!((r.stop, r.iterations, r.evaluations), (Stop::Tolerance, 0, 2));
}

#[test]
fn exhausted_budget_returns_the_best_endpoint() {
    // Given a single bisection step, then the smaller residual determines the reported estimate.
    let mut o = Options::<f64>::default();
    o.max_iter = 1;
    assert_eq!(
        brent(|x| x * x - 2.0, 0.0, 2.0, &o),
        Err(Error::IterationLimit {
            best: 1.0,
            bracket: (1.0, 2.0),
            iterations: 1,
            evaluations: 3,
        })
    );
}
