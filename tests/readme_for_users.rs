//! README.md is the crate page on crates.io: check its order and that it holds no repository-work text.

const README: &str = include_str!("../README.md");

fn heading(name: &str) -> Option<usize> {
    README
        .lines()
        .scan(0usize, |offset, line| {
            let start = *offset;
            *offset += line.len() + 1;
            Some((start, line))
        })
        .find(|(_, line)| line.trim_end() == name)
        .map(|(start, _)| start)
}

// Given the README, when its first line is read, then it is the crate name heading.
#[test]
fn first_line_is_crate_name() {
    assert_eq!(README.lines().next(), Some("# ricemath-roots"));
}

// Given the README, when its first paragraph is read, then it describes what the crate calculates.
#[test]
fn introduction_follows_title() {
    let intro = README
        .lines()
        .skip(1)
        .find(|line| !line.trim().is_empty())
        .expect("introduction paragraph");
    assert!(
        !intro.starts_with('#'),
        "an introduction comes before any section"
    );
    assert!(
        intro.contains("root"),
        "introduction names what the crate finds"
    );
}

// Given the README, when the main headings are found, then they come in the new section order.
#[test]
fn main_headings_in_order() {
    let names = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ];
    let mut last = 0;
    for name in names {
        let at = heading(name).unwrap_or_else(|| panic!("missing {name}"));
        assert!(at > last, "{name} is out of order");
        last = at;
    }
    let install = heading("## Install").expect("## Install");
    let quick = heading("## Quick start").expect("## Quick start");
    let install_text = &README[install..quick];
    assert!(install_text.contains("cargo add ricemath-roots"));
    assert!(install_text.contains("ricemath-roots = \"0.1\""));
    assert!(heading("## Other languages").is_none());
}

// Given the README, when its start is read, then the Languages line comes before Install.
#[test]
fn languages_line_before_install() {
    let languages = README.find("**Languages:**").expect("Languages line");
    assert!(languages < heading("## Install").expect("## Install"));
}

// Given the README, when its end is read, then it holds the footer and the page-check line.
#[test]
fn footer_and_release_notes() {
    assert!(README.contains("(2026-12-08)"));
    assert!(README.contains("https://justanyone.com"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
}

// Given the README, when it is searched, then no repository-work or publish-state text occurs.
#[test]
fn no_repository_work_text() {
    for banned in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(
            !README.contains(banned),
            "README.md must not contain {banned:?}"
        );
    }
}

// Given the README, when a Rust example has a `use` line, then it names only std, core, alloc or ricemath_roots.
#[test]
fn rust_examples_import_only_this_crate_or_std() {
    let allowed = ["std", "core", "alloc", "ricemath_roots"];
    let mut in_rust = false;
    let mut bad = Vec::new();
    for (number, line) in README.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            in_rust = trimmed == "```rust";
            continue;
        }
        if !in_rust {
            continue;
        }
        if let Some(path) = trimmed.strip_prefix("use ") {
            let root = path
                .trim_start_matches('{')
                .split("::")
                .next()
                .unwrap_or("")
                .trim();
            if !allowed.contains(&root) {
                bad.push(format!("line {}: {trimmed}", number + 1));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "README Rust examples import another crate: {bad:?}"
    );
}
