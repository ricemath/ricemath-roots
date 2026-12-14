//! Runnable public-API examples from the README and how-to guides.

use std::cell::RefCell;

thread_local! {
    static PRINTED: RefCell<String> = const { RefCell::new(String::new()) };
}

// Each README example prints with this macro, so the test can compare the text.
macro_rules! println {
    ($($arg:tt)*) => {
        PRINTED.with(|printed| {
            let mut printed = printed.borrow_mut();
            printed.push_str(&format!($($arg)*));
            printed.push('\n');
        })
    };
}

// Compare the text that example `n` printed with the `text` block after it in the README.
fn check_printed(n: usize) {
    let readme = include_str!("../README.md");
    let block = readme.split("```rust\n").nth(n).expect("README example");
    let (_, after) = block
        .split_once("```\n\nPrinted result:\n\n```text\n")
        .expect("a printed result follows the example");
    let expected = after.split("\n```").next().unwrap_or_default();
    let printed = PRINTED.with(|printed| printed.borrow().clone());
    if printed.trim_end() != expected {
        eprintln!("PRINTED-{n}-BEGIN\n{}\nPRINTED-{n}-END", printed.trim_end());
    }
    assert_eq!(printed.trim_end(), expected, "example {n}");
}

// Given README example 1, when it runs, then it prints the result in the README.
#[test]
fn readme_quick_start_block_1() {
    use ricemath_roots::{Error, Options, brent};

    fn main() -> Result<(), Error<f64>> {
        let options = Options::<f64>::default();
        let root = brent(|x: f64| x * x - 2.0, 0.0, 2.0, &options)?;
        println!("root = {:.9}", root.root);
        println!("f(root) = {:e}", root.value);
        println!("stop = {:?}", root.stop);
        println!(
            "iterations = {}, calls of f = {}",
            root.iterations, root.evaluations
        );
        Ok(())
    }
    main().unwrap();
    check_printed(1);
}

// Given README example 2, when it runs, then it prints the result in the README.
#[test]
fn readme_quick_start_block_2() {
    use ricemath_roots::{Error, Options, brent};

    fn main() {
        let options = Options::<f64>::default();
        // f(x) = x * x + 1 is positive everywhere: the interval has no sign change.
        match brent(|x: f64| x * x + 1.0, 0.0, 2.0, &options) {
            Ok(root) => println!("root = {}", root.root),
            Err(Error::NoSignChange { f_lo, f_hi, .. }) => {
                println!("no sign change: f(a) = {f_lo}, f(b) = {f_hi}");
            }
            Err(other) => println!("other error: {other:?}"),
        }
    }
    main();
    check_printed(2);
}

// Given README example 3, when it runs, then it prints the result in the README.
#[test]
fn readme_quick_start_block_3() {
    let result: Result<(), ricemath_roots::Error<f64>> = (|| {
        use ricemath_roots::{Options, bisect};

        let options = Options::<f64>::default();
        let root = bisect(|x: f64| x * x - 2.0, 0.0, 2.0, &options)?;
        println!("root = {:.9}", root.root);
        println!("stop = {:?}", root.stop);
        println!("calls of f = {}", root.evaluations);

        Ok::<(), ricemath_roots::Error<f64>>(())
    })();
    result.unwrap();
    check_printed(3);
}

// Given README example 4, when it runs, then it prints the result in the README.
#[test]
fn readme_quick_start_block_4() {
    let result: Result<(), ricemath_roots::Error<f64>> = (|| {
        use ricemath_roots::{Options, brent};

        let options = Options::<f64>::default();
        let root = brent(|x: f64| x * x - 2.0, 0.0, 2.0, &options)?;
        println!("root = {:.9}", root.root);
        println!("stop = {:?}", root.stop);
        println!("calls of f = {}", root.evaluations);

        Ok::<(), ricemath_roots::Error<f64>>(())
    })();
    result.unwrap();
    check_printed(4);
}

// Given README example 5, when it runs, then it prints the result in the README.
#[test]
fn readme_quick_start_block_5() {
    let result: Result<(), ricemath_roots::Error<f64>> = (|| {
        use ricemath_roots::{Options, toms748};

        let options = Options::<f64>::default();
        let root = toms748(|x: f64| x * x - 2.0, 0.0, 2.0, &options)?;
        println!("root = {:.9}", root.root);
        println!("stop = {:?}", root.stop);
        println!("calls of f = {}", root.evaluations);

        Ok::<(), ricemath_roots::Error<f64>>(())
    })();
    result.unwrap();
    check_printed(5);
}

// Given README example 6, when it runs, then it prints the result in the README.
#[test]
fn readme_quick_start_block_6() {
    let result: Result<(), ricemath_roots::Error<f64>> = (|| {
        use ricemath_roots::{Options, chandrupatla};

        let options = Options::<f64>::default();
        let root = chandrupatla(|x: f64| x * x - 2.0, 0.0, 2.0, &options)?;
        println!("root = {:.9}", root.root);
        println!("stop = {:?}", root.stop);
        println!("calls of f = {}", root.evaluations);

        Ok::<(), ricemath_roots::Error<f64>>(())
    })();
    result.unwrap();
    check_printed(6);
}

// Given README example 7, when it runs, then it prints the result in the README.
#[test]
fn readme_quick_start_block_7() {
    let result: Result<(), ricemath_roots::Error<f64>> = (|| {
        use ricemath_roots::{Options, itp};

        let options = Options::<f64>::default();
        let root = itp(|x: f64| x * x - 2.0, 0.0, 2.0, &options)?;
        println!("root = {:.9}", root.root);
        println!("stop = {:?}", root.stop);
        println!("calls of f = {}", root.evaluations);

        Ok::<(), ricemath_roots::Error<f64>>(())
    })();
    result.unwrap();
    check_printed(7);
}

// Given README example 8, when it runs, then it prints the result in the README.
#[test]
fn readme_quick_start_block_8() {
    let result: Result<(), ricemath_roots::Error<f64>> = (|| {
        use ricemath_roots::{Options, ridders};

        let options = Options::<f64>::default();
        let root = ridders(|x: f64| x * x - 2.0, 0.0, 2.0, &options)?;
        println!("root = {:.9}", root.root);
        println!("stop = {:?}", root.stop);
        println!("calls of f = {}", root.evaluations);

        Ok::<(), ricemath_roots::Error<f64>>(())
    })();
    result.unwrap();
    check_printed(8);
}

// Given README example 9, when it runs, then it prints the result in the README.
#[test]
fn readme_quick_start_block_9() {
    let result: Result<(), ricemath_roots::Error<f64>> = (|| {
        use ricemath_roots::{Options, newton};

        let options = Options::<f64>::default();
        let f = |x: f64| (x * x - 2.0, 2.0 * x);
        let root = newton(f, 0.0, 2.0, 1.0, &options)?;
        println!("root = {:.9}", root.root);
        println!("stop = {:?}", root.stop);
        println!("calls of f = {}", root.evaluations);

        Ok::<(), ricemath_roots::Error<f64>>(())
    })();
    result.unwrap();
    check_printed(9);
}

// Given README example 10, when it runs, then it prints the result in the README.
#[test]
fn readme_quick_start_block_10() {
    let result: Result<(), ricemath_roots::Error<f64>> = (|| {
        use ricemath_roots::{Options, halley};

        let options = Options::<f64>::default();
        let f = |x: f64| (x * x - 2.0, 2.0 * x, 2.0);
        let root = halley(f, 0.0, 2.0, 1.0, &options)?;
        println!("root = {:.9}", root.root);
        println!("stop = {:?}", root.stop);
        println!("calls of f = {}", root.evaluations);

        Ok::<(), ricemath_roots::Error<f64>>(())
    })();
    result.unwrap();
    check_printed(10);
}

// Given README example 11, when it runs, then it prints the result in the README.
#[test]
fn readme_quick_start_block_11() {
    let result: Result<(), ricemath_roots::Error<f64>> = (|| {
        use ricemath_roots::expand_bracket;

        let found = expand_bracket(|x: f64| x * x * x - 10.0, 0.0, 1.0, 2.0, 20)?;
        println!("lo = {}, hi = {}", found.lo, found.hi);
        println!("f(lo) = {}, f(hi) = {}", found.f_lo, found.f_hi);
        println!("calls of f = {}", found.evaluations);

        Ok::<(), ricemath_roots::Error<f64>>(())
    })();
    result.unwrap();
    check_printed(11);
}

// Given README example 12, when it runs, then it prints the result in the README.
#[test]
fn readme_quick_start_block_12() {
    let result: Result<(), ricemath_roots::Error<f64>> = (|| {
        use ricemath_roots::Options;

        let options = Options::<f64>::default();
        println!("xtol = {:e}", options.xtol);
        println!("rtol = {:e}", options.rtol);
        println!("max_iter = {}", options.max_iter);

        Ok::<(), ricemath_roots::Error<f64>>(())
    })();
    result.unwrap();
    check_printed(12);
}

// Given README example 13, when it runs, then it prints the result in the README.
#[test]
fn readme_quick_start_block_13() {
    let result: Result<(), ricemath_roots::Error<f64>> = (|| {
        use ricemath_roots::Options;

        let options = Options::<f64>::default();
        println!("width at x = 1000: {:e}", options.tolerance(1000.0));

        Ok::<(), ricemath_roots::Error<f64>>(())
    })();
    result.unwrap();
    check_printed(13);
}

// Given README example 14, when it runs, then it prints the result in the README.
#[test]
fn readme_quick_start_block_14() {
    let result: Result<(), ricemath_roots::Error<f64>> = (|| {
        use ricemath_roots::Options;

        let options = Options::<f64>::default();
        println!("{}", options.converged(1.0, 1.0 + 1e-13, 1.0));
        println!("{}", options.converged(1.0, 1.001, 1.0));

        Ok::<(), ricemath_roots::Error<f64>>(())
    })();
    result.unwrap();
    check_printed(14);
}

// Given README example 15, when it runs, then it prints the result in the README.
#[test]
fn readme_quick_start_block_15() {
    let result: Result<(), ricemath_roots::Error<f64>> = (|| {
        use ricemath_roots::Options;

        let mut options = Options::<f64>::default();
        options.xtol = -1.0;
        println!("{:?}", options.validate());

        Ok::<(), ricemath_roots::Error<f64>>(())
    })();
    result.unwrap();
    check_printed(15);
}

// Given README example 16, when it runs, then it prints the result in the README.
#[test]
fn readme_quick_start_block_16() {
    let result: Result<(), ricemath_roots::Error<f64>> = (|| {
        use ricemath_roots::batch::bisect_batch;
        use ricemath_roots::{Error, Options, Root};

        let a = [0.0, 0.0, 2.0];
        let b = [2.0, 3.0, 3.0];
        let options = Options::<f64>::default();
        let mut out: [Result<Root<f64>, Error<f64>>; 3] =
            std::array::from_fn(|_| Err(Error::InvalidInput { reason: "not set" }));
        let f = |_first: usize, xs: &[f64], values: &mut [f64]| {
            for (value, x) in values.iter_mut().zip(xs) {
                *value = x * x - 2.0;
            }
        };
        bisect_batch(f, &a, &b, &options, &mut out).expect("the lists have the same length");
        for result in &out {
            match result {
                Ok(root) => println!("root = {:.9}", root.root),
                Err(error) => println!("error: {error:?}"),
            }
        }

        Ok::<(), Error<f64>>(())
    })();
    result.unwrap();
    check_printed(16);
}

// Given README example 17, when it runs, then it prints the result in the README.
#[test]
fn readme_quick_start_block_17() {
    let result: Result<(), ricemath_roots::Error<f64>> = (|| {
        use ricemath_roots::batch::chandrupatla_batch;
        use ricemath_roots::{Error, Options, Root};

        let a = [0.0, 0.0, 2.0];
        let b = [2.0, 3.0, 3.0];
        let options = Options::<f64>::default();
        let mut out: [Result<Root<f64>, Error<f64>>; 3] =
            std::array::from_fn(|_| Err(Error::InvalidInput { reason: "not set" }));
        let f = |_first: usize, xs: &[f64], values: &mut [f64]| {
            for (value, x) in values.iter_mut().zip(xs) {
                *value = x * x - 2.0;
            }
        };
        chandrupatla_batch(f, &a, &b, &options, &mut out).expect("the lists have the same length");
        for result in &out {
            match result {
                Ok(root) => println!("root = {:.9}", root.root),
                Err(error) => println!("error: {error:?}"),
            }
        }

        Ok::<(), Error<f64>>(())
    })();
    result.unwrap();
    check_printed(17);
}

// Given README example 18, when it runs, then it prints the result in the README.
#[test]
fn readme_quick_start_block_18() {
    let result: Result<(), ricemath_roots::Error<f64>> = (|| {
        use ricemath_roots::batch::batch_kernel;

        let known = ["scalar", "x86-64-v3 avx2", "aarch64 neon"];
        println!("known kernel: {}", known.contains(&batch_kernel()));

        Ok::<(), ricemath_roots::Error<f64>>(())
    })();
    result.unwrap();
    check_printed(18);
}

// Given README example 19, when it runs, then it prints the result in the README.
#[test]
fn readme_quick_start_block_19() {
    let result: Result<(), ricemath_roots::Error<f64>> = (|| {
        use num_core::Dual;
        use ricemath_roots::implicit::attach_derivative;

        // The root of x * x - p = 0 for p = 4 is x = 2. The slope is 2 * x = 4.
        let p = Dual::<f64, 1>::variable(4.0, 0).unwrap();
        let residual = Dual::constant(2.0) * Dual::constant(2.0) - p;
        let d = attach_derivative(2.0, residual, 4.0).unwrap();
        println!("d root / d p = {:?}", d.parts());

        Ok::<(), ricemath_roots::Error<f64>>(())
    })();
    result.unwrap();
    check_printed(19);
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
