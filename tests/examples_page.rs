//! Repository-only checks for the worked examples page.

use std::path::Path;
use std::process::Command;

#[test]
fn worked_examples_run_and_match_their_printed_results() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let page_path = root.join("docs/pages/examples.md");
    if !page_path.exists() {
        eprintln!("docs/pages is absent from the packaged crate; skipping repository page check");
        return;
    }
    let page = std::fs::read_to_string(page_path).expect("worked examples page must be readable");
    let readme = std::fs::read_to_string(root.join("README.md")).expect("README must be readable");
    assert!(
        readme.contains(
            "https://github.com/ricemath/ricemath-roots/blob/main/docs/pages/examples.md"
        )
    );
    let examples = page.split("\n## ").skip(1).collect::<Vec<_>>();
    assert!(examples.len() >= 3, "page needs at least three examples");

    for example in examples {
        let rust = fenced_block(example, "rust");
        let python = fenced_block(example, "python");
        let printed = fenced_block(example, "text");
        assert!(
            example.lines().count() > 4,
            "example needs a situation and meaning"
        );

        let output = Command::new("python3")
            .arg("-c")
            .arg(python)
            .output()
            .expect("python3 must be available for the repository page check");
        assert!(
            output.status.success(),
            "Python example failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let actual = String::from_utf8(output.stdout).expect("Python output must be UTF-8");
        assert_eq!(
            actual.trim_end(),
            printed.trim_end(),
            "Python printed result"
        );

        if rust.contains("brent(|time: f64| 150.0 - 75.0 * time") {
            use ricemath_roots::{Options, brent};
            let root = brent(
                |time: f64| 150.0 - 75.0 * time,
                0.0,
                4.0,
                &Options::<f64>::default(),
            )
            .expect("travel time root");
            assert_eq!(format!("time = {:.1} hours", root.root), printed.trim());
        } else if rust.contains("stiffness_n_per_m * extension_m - load_n") {
            use ricemath_roots::{Options, brent};
            let root = brent(
                |extension_m: f64| 200.0 * extension_m - 30.0,
                0.0,
                1.0,
                &Options::<f64>::default(),
            )
            .expect("spring extension root");
            assert_eq!(
                format!("extension = {:.3} metres", root.root),
                printed.trim()
            );
        } else if rust.contains("let decay = libm::exp(-0.1 * time_min)") {
            use ricemath_roots::{Options, newton};
            let root = newton(
                |time_min: f64| {
                    let decay = libm::exp(-0.1 * time_min);
                    (20.0 + 70.0 * decay - 40.0, -7.0 * decay)
                },
                0.0,
                30.0,
                10.0,
                &Options::<f64>::default(),
            )
            .expect("cooling time root");
            assert_eq!(format!("time = {:.3} minutes", root.root), printed.trim());
        } else {
            panic!("worked example has no matching Rust execution check");
        }
    }
}

fn fenced_block<'a>(text: &'a str, language: &str) -> &'a str {
    text.split(&format!("```{language}\n"))
        .nth(1)
        .and_then(|tail| tail.split_once("\n```").map(|(body, _)| body))
        .unwrap_or_else(|| panic!("example needs a closed {language} block"))
}
