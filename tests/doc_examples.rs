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
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut pages = vec![root.join("README.md")];
    pages.extend(
        std::fs::read_dir(root.join("docs/guide"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "md")),
    );
    for page in pages {
        let guide = std::fs::read_to_string(&page).unwrap();
        let name = page.file_name().unwrap();
        if name != "README.md" && name != "index.md" {
            assert!(guide.lines().count() <= 70);
            assert!(guide.contains("```rust\n"));
        }
        let prefix = if page.file_name().unwrap() == "README.md" {
            "readme_quick_start".to_owned()
        } else {
            page.file_stem()
                .unwrap()
                .to_str()
                .unwrap()
                .replace('-', "_")
        };
        for (i, block) in guide.split("```rust\n").skip(1).enumerate() {
            assert!(block.contains("```"), "unclosed Rust block");
            let body = block.split("```").next().unwrap_or_default();
            let body = body.lines().map(str::trim).collect::<Vec<_>>().join("\n");
            let name = format!("fn {prefix}_block_{}()", i + 1);
            let test = normalized
                .split_once(&name)
                .unwrap_or_else(|| panic!("missing example test: {name}"))
                .1
                .split("#[test]")
                .next()
                .unwrap();
            assert!(
                test.contains(&body),
                "{name} must contain the documented block"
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

// Given the README task groups, when readers open the index, then every group has a guide.
#[test]
fn guide_index_covers_readme_task_groups_and_questions() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let index =
        std::fs::read_to_string(root.join("docs/guide/index.md")).expect("guide index must exist");
    assert!(index.contains("## Which function do I need?"));
    let readme = include_str!("../README.md");
    let groups = readme
        .split("## What you can calculate\n")
        .nth(1)
        .expect("README task groups")
        .split("\n## ")
        .next()
        .unwrap();
    for target in markdown_link_targets(groups) {
        let page = target.strip_prefix("docs/guide/").expect("guide task link");
        if page == "index.md" {
            continue;
        }
        assert!(
            index.contains(&format!("({page})")),
            "missing task page: {page}"
        );
    }
    for entry in std::fs::read_dir(root.join("docs/guide")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|ext| ext == "md") {
            let name = path.file_name().unwrap().to_str().unwrap();
            if name != "index.md" {
                assert!(
                    index.contains(&format!("({name})")),
                    "unlisted guide: {name}"
                );
            }
        }
    }
    for name in [
        "bisect",
        "brent",
        "toms748",
        "chandrupatla",
        "itp",
        "ridders",
        "newton",
        "halley",
        "expand_bracket",
    ] {
        assert!(
            index.lines().any(|line| line.starts_with('|')
                && line.contains(&format!("`{name}`"))
                && line.contains("](")),
            "question map must link {name} to a guide"
        );
    }
}

fn markdown_link_targets(markdown: &str) -> Vec<&str> {
    markdown
        .split("](")
        .skip(1)
        .map(|tail| tail.split_once(')').expect("closed Markdown link").0)
        .collect()
}

// Given repository documentation, when links are followed, then targets stay in the checkout and exist.
#[test]
fn readme_and_guide_links_resolve() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .canonicalize()
        .unwrap();
    let mut pages = vec![root.join("README.md")];
    pages.extend(
        std::fs::read_dir(root.join("docs/guide"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "md")),
    );
    for page in pages {
        let markdown = std::fs::read_to_string(&page).unwrap();
        for target in markdown_link_targets(&markdown) {
            let path = target.split('#').next().unwrap();
            assert!(!path.contains("://"), "unexpected external link: {target}");
            let resolved = if path.is_empty() {
                page.clone()
            } else {
                page.parent().unwrap().join(path)
            };
            let resolved = resolved
                .canonicalize()
                .unwrap_or_else(|err| panic!("{}: broken link {target}: {err}", page.display()));
            assert!(
                resolved.starts_with(&root),
                "link leaves repository: {target}"
            );
        }
    }
}
