//! Given the Alire manifest ada/alire.toml, when it is read, then every field the
//! Alire index needs is present, and its version equals Cargo.toml.
//! Plain line parsing is used: the manifest holds only strings and lists, so no
//! new dev-dependency is needed.

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_else(|error| panic!("{path}: {error}"))
}

// Returns the raw value text after `key =`, for the first line that starts with the key.
fn value(text: &str, key: &str) -> Option<String> {
    for line in text.lines() {
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed.strip_prefix(key) {
            if let Some(v) = rest.trim_start().strip_prefix('=') {
                return Some(v.trim().to_string());
            }
        }
    }
    None
}

fn quoted(raw: &str) -> String {
    raw.trim().trim_matches('"').to_string()
}

#[test]
fn alire_manifest_has_every_index_field() {
    let manifest = read("ada/alire.toml");
    for key in [
        "name",
        "version",
        "description",
        "long-description",
        "licenses",
        "authors",
        "maintainers",
        "maintainers-logins",
        "website",
        "tags",
        "project-files",
    ] {
        assert!(value(&manifest, key).is_some(), "ada/alire.toml lacks {key}");
    }
    assert!(manifest.contains("long-description = \"\"\""));
    assert!(manifest.contains("https://ricemath.com/roots"));
    assert!(manifest.contains("maintainers-logins = [\"justanyone\"]"));
    let description = quoted(&value(&manifest, "description").unwrap());
    assert!(
        description.chars().count() <= 72,
        "description is {} characters, more than 72",
        description.chars().count()
    );
}

#[test]
fn alire_manifest_version_equals_cargo() {
    let manifest = read("ada/alire.toml");
    let cargo = read("Cargo.toml");
    let alire_version = quoted(&value(&manifest, "version").expect("alire version"));
    let cargo_version = quoted(&value(&cargo, "version").expect("cargo version"));
    assert_eq!(alire_version, cargo_version);
}
