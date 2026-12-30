//! Given the package descriptions of Cargo.toml, python/pyproject.toml and wasm/js/package.json,
//! when they are read, then each names its groups of functions, has no claim the package lacks,
//! and stays within its length and keyword limits.

use std::fs;
use std::path::PathBuf;

fn read(rel: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(rel);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
}

/// The text between the first pair of double quotes on the first line that starts with `prefix`.
fn quoted_after(text: &str, prefix: &str) -> String {
    let line = text
        .lines()
        .find(|l| l.trim_start().starts_with(prefix))
        .unwrap_or_else(|| panic!("no line starts with {prefix:?}"));
    line.split('"')
        .nth(1)
        .unwrap_or_else(|| panic!("no quote in {line:?}"))
        .to_string()
}

/// Every double-quoted string on the first line that starts with `prefix`.
fn quoted_list(text: &str, prefix: &str) -> Vec<String> {
    let line = text
        .lines()
        .find(|l| l.trim_start().starts_with(prefix))
        .unwrap_or_else(|| panic!("no line starts with {prefix:?}"));
    line.split('"')
        .enumerate()
        .filter(|(i, _)| i % 2 == 1)
        .map(|(_, s)| s.to_string())
        .collect()
}

fn rust_description() -> String {
    quoted_after(&read("Cargo.toml"), "description =")
}

fn python_description() -> String {
    quoted_after(&read("python/pyproject.toml"), "description =")
}

fn js_description() -> String {
    // The JSON line is `  "description": "<text>",`: the value is the fourth quote-split field.
    let text = read("wasm/js/package.json");
    let line = text
        .lines()
        .find(|l| l.trim_start().starts_with("\"description\""))
        .expect("no description line in package.json");
    line.split('"')
        .nth(3)
        .expect("no description value")
        .to_string()
}

#[test]
fn given_rust_description_when_measured_then_at_most_250_characters() {
    // Given the Cargo.toml description, when its characters are counted, then there are at most 250.
    let d = rust_description();
    assert!(d.chars().count() <= 250, "{} chars: {d}", d.chars().count());
}

#[test]
fn given_python_and_js_descriptions_when_measured_then_at_most_200_characters() {
    // Given the Python and JavaScript descriptions, when counted, then each has at most 200 characters.
    for d in [python_description(), js_description()] {
        assert!(d.chars().count() <= 200, "{} chars: {d}", d.chars().count());
    }
}

#[test]
fn given_rust_keywords_when_counted_then_at_most_five_and_crates_io_valid() {
    // Given the Cargo.toml keywords, when counted, then there are at most 5, each at most 20 characters,
    // made of letters, digits, '-' or '_', and starting with a letter.
    let keys = quoted_list(&read("Cargo.toml"), "keywords =");
    assert!(keys.len() <= 5, "{keys:?}");
    for k in &keys {
        assert!(k.chars().count() <= 20, "{k}");
        assert!(k.starts_with(|c: char| c.is_ascii_alphabetic()), "{k}");
        assert!(
            k.chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'),
            "{k}"
        );
    }
}

#[test]
fn given_each_description_when_read_then_it_names_its_groups() {
    // Given the Rust description, when read, then it names the scalar, polynomial, count, and system groups.
    let r = rust_description();
    for word in [
        "Brent",
        "polynomial",
        "quadratic",
        "cubic",
        "real-root",
        "systems of equations",
    ] {
        assert!(r.contains(word), "Rust description lacks {word}: {r}");
    }
    // Given the Python description, when read, then it names the scalar, polynomial and system groups.
    let p = python_description();
    for word in ["zero of a function", "polynomial", "systems of equations"] {
        assert!(p.contains(word), "Python description lacks {word}: {p}");
    }
    // Given the JavaScript description, when read, then it names the scalar root finders.
    let j = js_description();
    for word in ["scalar function", "Brent", "Newton"] {
        assert!(j.contains(word), "JS description lacks {word}: {j}");
    }
}

#[test]
fn given_each_description_when_read_then_it_claims_no_missing_group() {
    // Given the JavaScript module has no polynomial or system solver, when its description is read,
    // then it names neither.
    let j = js_description().to_lowercase();
    assert!(
        !j.contains("polynomial") && !j.contains("system") && !j.contains("quadratic"),
        "{j}"
    );
    // Given the Python package has no real-root counting, when its description is read, then it names none.
    let p = python_description().to_lowercase();
    assert!(!p.contains("count") && !p.contains("isolat"), "{p}");
    // Given the Rust description does not claim allocation, when read, then it names no allocation.
    assert!(!rust_description().to_lowercase().contains("alloc"));
}
