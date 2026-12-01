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

#[test]
fn guide_blocks_match_runnable_tests() {
    let source = include_str!("doc_examples.rs");
    let normalized = source.lines().map(str::trim).collect::<Vec<_>>().join("\n");
    let guides = [
        include_str!("../docs/guide/find-root-without-derivatives.md"),
        include_str!("../docs/guide/find-root-with-derivatives.md"),
        include_str!("../docs/guide/expand-interval-to-bracket-root.md"),
        include_str!("../docs/guide/find-root-with-bisection.md"),
    ];
    for guide in guides {
        assert!(guide.lines().count() <= 70);
        assert!(guide.contains("```rust\n"));
        for block in guide.split("```rust\n").skip(1) {
            assert!(block.contains("```"), "unclosed Rust block");
            let body = block.split("```").next().unwrap_or_default();
            let body = body.lines().map(str::trim).collect::<Vec<_>>().join("\n");
            assert!(
                normalized.contains(&body),
                "guide block must match a test body"
            );
        }
    }
}

#[test]
fn guide_edge_inputs_and_error_handling() -> Result<(), ricemath_roots::Error<f64>> {
    use ricemath_roots::{Error, Options, Stop, bisect, brent, expand_bracket, halley, newton};

    let options = Options::<f64>::default();
    let endpoint = bisect(|x| x, 0.0, 0.0, &options)?;
    assert_eq!(endpoint.stop, Stop::ExactZero);
    assert!(matches!(
        brent(|x| x * x + 1.0, -1.0, 1.0, &options),
        Err(Error::NoSignChange { .. })
    ));
    assert!(matches!(
        brent(|_| f64::NAN, 0.0, 1.0, &options),
        Err(Error::NonFiniteValue { .. })
    ));
    assert!(matches!(
        expand_bracket(|x: f64| x - 2.0, 0.0, 1.0, 2.0, 0),
        Err(Error::NoSignChange { .. })
    ));
    assert!(matches!(
        expand_bracket(|x: f64| x, -1.0, 1.0, 1.0, 1),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        newton(|x| (x, 1.0), -1.0, 1.0, 2.0, &options),
        Err(Error::InvalidInput { .. })
    ));
    let n = newton(|x| (x * x - 2.0, 0.0), 0.0, 2.0, 1.0, &options)?;
    let h = halley(
        |x| (x * x - 2.0, f64::NAN, f64::NAN),
        0.0,
        2.0,
        1.0,
        &options,
    )?;
    for root in [n, h] {
        assert!((root.root - core::f64::consts::SQRT_2).abs() <= options.tolerance(root.root));
    }
    Ok(())
}
