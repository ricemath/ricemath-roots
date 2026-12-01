//! Runnable public-API examples from the README.

#[test]
fn readme_quick_start_block_1() -> Result<(), ricemath_roots::Error<f64>> {
    use ricemath_roots::{Options, brent};
    let options = Options::<f64>::default();
    let root = brent(
        |x| x * x - 2.0,
        0.0, 2.0,
        &options,
    )?;
    assert!(root.bracket.0 <= root.root && root.root <= root.bracket.1);
    assert!(root.value.abs() < 1e-10);
    Ok(())
}
