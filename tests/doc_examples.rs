//! Runnable public-API examples from the README and how-to guides.

#[test]
fn readme_quick_start_block_1() -> Result<(), ricemath_roots::Error<f64>> {
    use ricemath_roots::{Options, brent};

    let f = |x: f64| x * x - 2.0;
    let options = Options::<f64>::default();
    let root = brent(f, 0.0, 2.0, &options)?;

    assert!(root.bracket.0 <= root.root && root.root <= root.bracket.1);
    assert!(root.value.abs() < 1e-10);

    Ok::<(), ricemath_roots::Error<f64>>(())
}

#[test]
fn find_root_without_derivatives_block_1() -> Result<(), ricemath_roots::Error<f64>> {
    use ricemath_roots::{Options, brent};
    use std::io::Write;

    // x and f(x) are dimensionless; the bracket is [0, 2].
    let options = Options::<f64>::default();
    let root = brent(|x| x * x - 2.0, 0.0, 2.0, &options)?;
    assert!((root.root - core::f64::consts::SQRT_2).abs() <= options.tolerance(root.root));
    assert!(
        writeln!(
            std::io::stdout(),
            "root = {}, f(root) = {} (dimensionless)",
            root.root,
            root.value
        )
        .is_ok()
    );
    Ok::<(), ricemath_roots::Error<f64>>(())
}

#[test]
fn find_root_with_derivatives_block_1() -> Result<(), ricemath_roots::Error<f64>> {
    use ricemath_roots::{Options, halley, newton};
    use std::io::Write;

    // x, f(x), and derivatives are dimensionless; x0 = 1 is in [0, 2].
    let options = Options::<f64>::default();
    let n = newton(|x| (x * x - 2.0, 2.0 * x), 0.0, 2.0, 1.0, &options)?;
    let h = halley(|x| (x * x - 2.0, 2.0 * x, 2.0), 0.0, 2.0, 1.0, &options)?;
    for root in [n, h] {
        assert!((root.root - core::f64::consts::SQRT_2).abs() <= options.tolerance(root.root));
        assert!(
            writeln!(
                std::io::stdout(),
                "root = {}, f(root) = {} (dimensionless)",
                root.root,
                root.value
            )
            .is_ok()
        );
    }
    Ok::<(), ricemath_roots::Error<f64>>(())
}

#[test]
fn expand_interval_to_bracket_root_block_1() -> Result<(), ricemath_roots::Error<f64>> {
    use ricemath_roots::{Options, bisect, expand_bracket};
    use std::io::Write;

    // x and f(x) are dimensionless; start with [0, 1], factor 2, at most 4 steps.
    let f = |x: f64| x - 2.0;
    let bracket = expand_bracket(f, 0.0, 1.0, 2.0, 4)?;
    assert!(bracket.f_lo <= 0.0 && bracket.f_hi >= 0.0);
    let options = Options::<f64>::default();
    let root = bisect(f, bracket.lo, bracket.hi, &options)?;
    assert!((root.root - 2.0).abs() <= options.tolerance(root.root));
    assert!(
        writeln!(
            std::io::stdout(),
            "root = {}, f(root) = {} (dimensionless)",
            root.root,
            root.value
        )
        .is_ok()
    );
    Ok::<(), ricemath_roots::Error<f64>>(())
}

#[test]
fn find_root_with_bisection_block_1() -> Result<(), ricemath_roots::Error<f32>> {
    use ricemath_roots::{Options, bisect};
    use std::io::Write;

    // x and f(x) are dimensionless; reversed ends are accepted, also for f32.
    let options = Options::<f32>::default();
    let root = bisect(|x| x * x - 2.0, 2.0, 0.0, &options)?;
    assert!((root.root - core::f32::consts::SQRT_2).abs() <= options.tolerance(root.root));
    assert!(root.bracket.0 <= root.root && root.root <= root.bracket.1);
    assert!(
        writeln!(
            std::io::stdout(),
            "root = {}, f(root) = {} (dimensionless)",
            root.root,
            root.value
        )
        .is_ok()
    );
    Ok::<(), ricemath_roots::Error<f32>>(())
}
