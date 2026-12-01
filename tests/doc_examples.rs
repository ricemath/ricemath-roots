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
fn guide_blocks_match_runnable_tests() {
    let source = include_str!("doc_examples.rs");
    let guides = [
        include_str!("../docs/guide/find-root-without-derivatives.md"),
        include_str!("../docs/guide/find-root-with-derivatives.md"),
        include_str!("../docs/guide/expand-interval-to-bracket-root.md"),
        include_str!("../docs/guide/find-root-with-bisection.md"),
    ];
    for guide in guides {
        assert!(guide.lines().count() <= 70);
        let blocks: Vec<_> = guide.split("```rust\n").skip(1).collect();
        assert!(!blocks.is_empty());
        for block in blocks {
            let body = block.split("```").next().unwrap().trim_end();
            let indented = body.lines().map(|line| {
                if line.is_empty() { String::new() } else { format!("    {line}") }
            }).collect::<Vec<_>>().join("\n");
            assert!(source.contains(&indented), "guide block must match a test body");
        }
    }
}
