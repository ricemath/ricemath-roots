//! Offline checks of the Alire manifest ada/alire.toml and the Ada install lines in docs/ada.md.

const MANIFEST: &str = include_str!("../ada/alire.toml");
const CARGO: &str = include_str!("../Cargo.toml");
const ADA_DOC: &str = include_str!("../docs/ada.md");

const FIELDS: [&str; 9] = [
    "name",
    "version",
    "description",
    "long-description",
    "authors",
    "maintainers",
    "maintainers-logins",
    "website",
    "tags",
];

// Value of `key = "..."` at the start of a line, without quotes.
fn value(text: &str, key: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let rest = line.strip_prefix(key)?.trim_start();
        let rest = rest.strip_prefix('=')?.trim();
        Some(rest.trim_matches('"').to_string())
    })
}

// A field is present when a line starts with its key before the `=`.
fn has_key(text: &str, key: &str) -> bool {
    text.lines()
        .any(|line| line.split('=').next().map(str::trim) == Some(key))
}

fn cargo_version() -> String {
    // The version of the [package] table is the first `version =` line.
    CARGO
        .lines()
        .find_map(|line| {
            line.strip_prefix("version = \"")
                .and_then(|r| r.strip_suffix('"'))
        })
        .expect("Cargo.toml has a version")
        .to_string()
}

#[test]
fn given_manifest_when_read_then_every_index_field_is_present() {
    for key in FIELDS {
        assert!(has_key(MANIFEST, key), "missing field {key}");
    }
    assert!(has_key(MANIFEST, "licenses"));
    assert!(has_key(MANIFEST, "project-files"));
}

#[test]
fn given_manifest_when_read_then_people_are_the_owner_only() {
    assert!(MANIFEST.contains("authors = [\"Kevin J. Rice\"]"));
    assert!(MANIFEST.contains("maintainers = [\"Kevin J. Rice <info@ricemath.com>\"]"));
    assert!(MANIFEST.contains("maintainers-logins = [\"justanyone\"]"));
}

#[test]
fn given_manifest_when_read_then_version_equals_cargo_toml() {
    assert_eq!(value(MANIFEST, "version"), Some(cargo_version()));
}

#[test]
fn given_manifest_when_read_then_description_is_at_most_72_characters() {
    let description = value(MANIFEST, "description").expect("description");
    assert!(description.chars().count() <= 72, "{description}");
}

#[test]
fn given_ada_doc_when_read_then_it_shows_copy_install_line_and_no_index_line() {
    assert!(ADA_DOC.contains("alr with ricemath_roots --use=<path of the copy>/ada`"));
    assert!(!ADA_DOC.contains("alr with ricemath_roots`"));
}
