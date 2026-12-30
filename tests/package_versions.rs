//! Given every package file of the repository, when the versions are read,
//! then they are all the same (0.2.0). A vendored or third-party dependency is not a package file here.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

const EXPECTED: &str = "0.2.0";

fn read(rel: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(rel);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
}

/// The text of a joined file: the tool joins it from its parts, so a fresh clone needs no earlier `--write`.
fn shown(name: &str) -> String {
    let out = Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", name])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 runs");
    assert!(out.status.success(), "parts.py --show {name} failed");
    String::from_utf8(out.stdout).expect("utf-8 text")
}

/// The value of the first line that starts with `prefix`, between the first pair of quotes
/// or after the prefix when `quoted` is false.
fn line_value(text: &str, prefix: &str, quoted: bool) -> String {
    let line = text
        .lines()
        .find(|l| l.trim_start().starts_with(prefix))
        .unwrap_or_else(|| panic!("no line starts with {prefix:?}"));
    let rest = line.trim_start()[prefix.len()..].trim();
    if quoted {
        rest.split(['"', '\''])
            .nth(1)
            .unwrap_or_else(|| panic!("no quote in {line:?}"))
            .to_string()
    } else {
        rest.to_string()
    }
}

/// The version of the first `[[package]]` named `name` in a Cargo.lock.
fn lock_version(text: &str, name: &str) -> String {
    let marker = format!("name = \"{name}\"\nversion = \"");
    let start = text
        .find(&marker)
        .unwrap_or_else(|| panic!("{name} not in lock"))
        + marker.len();
    text[start..].split('"').next().unwrap().to_string()
}

fn versions() -> Vec<(&'static str, String)> {
    let cargo = |rel: &str| line_value(&read(rel), "version", true);
    let json = |rel: &str| {
        let t = read(rel);
        let line = t
            .lines()
            .find(|l| l.trim_start().starts_with("\"version\""))
            .unwrap();
        line.split('"').nth(3).unwrap().to_string()
    };
    let root_lock = read("Cargo.lock");
    let pyo3_lock = read("python/pyo3/Cargo.lock");
    let capi = read("capi/src/lib.rs");
    let capi_const = capi
        .lines()
        .find(|l| l.starts_with("const CORE_VERSION"))
        .unwrap()
        .split('"')
        .nth(1)
        .unwrap()
        .to_string();
    let mut all = vec![
        ("Cargo.toml", cargo("Cargo.toml")),
        ("capi/Cargo.toml", cargo("capi/Cargo.toml")),
        ("capi/src/lib.rs CORE_VERSION", capi_const),
        ("wasm/Cargo.toml", cargo("wasm/Cargo.toml")),
        ("wasm/js/package.json", json("wasm/js/package.json")),
        ("python/pyproject.toml", cargo("python/pyproject.toml")),
        ("python/pyo3/Cargo.toml", cargo("python/pyo3/Cargo.toml")),
        (
            "Cargo.lock ricemath-roots",
            lock_version(&root_lock, "ricemath-roots"),
        ),
        (
            "Cargo.lock ricemath-roots-capi",
            lock_version(&root_lock, "ricemath-roots-capi"),
        ),
        (
            "Cargo.lock ricemath-roots-wasm",
            lock_version(&root_lock, "ricemath-roots-wasm"),
        ),
        (
            "pyo3 lock ricemath-roots",
            lock_version(&pyo3_lock, "ricemath-roots"),
        ),
        (
            "pyo3 lock ricemath-roots-pyo3",
            lock_version(&pyo3_lock, "ricemath-roots-pyo3"),
        ),
    ];
    all.extend(other_languages());
    all
}

fn other_languages() -> Vec<(&'static str, String)> {
    let cargo = |rel: &str| line_value(&read(rel), "version", true);
    let json = |rel: &str| {
        let t = read(rel);
        let line = t
            .lines()
            .find(|l| l.trim_start().starts_with("\"version\""))
            .unwrap();
        line.split('"').nth(3).unwrap().to_string()
    };
    let go = read("go/roots.go");
    let excel_manifest = read("excel/manifest.xml");
    let excel_xml = excel_manifest
        .split("<Version>")
        .nth(1)
        .and_then(|s| s.split("</Version>").next())
        .unwrap()
        .to_string();
    vec![
        (
            "go/roots.go Version",
            line_value(&go, "const Version", true),
        ),
        (
            "perl/lib Roots.pm",
            line_value(
                &read("perl/lib/Math/RiceMath/Roots.pm"),
                "our $VERSION",
                true,
            )
            .trim_start_matches('v')
            .to_string(),
        ),
        (
            "perl/lib Roots.pm VERSION says",
            read("perl/lib/Math/RiceMath/Roots.pm")
                .split("This document describes version v")
                .nth(1)
                .unwrap()
                .split('.')
                .take(3)
                .collect::<Vec<_>>()
                .join("."),
        ),
        (
            "matlab/pkg/DESCRIPTION",
            line_value(&read("matlab/pkg/DESCRIPTION"), "Version:", false),
        ),
        ("excel/package.json", json("excel/package.json")),
        (
            "excel/manifest.xml",
            excel_xml
                .strip_suffix(".0")
                .unwrap_or(&excel_xml)
                .to_string(),
        ),
        ("ada/alire.toml", cargo("ada/alire.toml")),
        (
            "ada/src/ricemath_roots.ads",
            line_value(&read("ada/src/ricemath_roots.ads"), "Version :", false)
                .split('"')
                .nth(1)
                .unwrap()
                .to_string(),
        ),
        (
            "r/DESCRIPTION",
            line_value(&read("r/DESCRIPTION"), "Version:", false),
        ),
        ("fortran/fpm.toml", cargo("fortran/fpm.toml")),
    ]
}

#[test]
fn every_package_file_has_the_same_version() {
    let all = versions();
    let first = &all[0].1;
    let differ: Vec<_> = all.iter().filter(|(_, v)| v != first).collect();
    assert!(
        differ.is_empty(),
        "versions differ from {first}: {differ:?}"
    );
}

#[test]
fn the_version_is_0_2_0() {
    for (file, version) in versions() {
        assert_eq!(version, EXPECTED, "{file}");
    }
}

#[test]
fn the_changelog_has_a_0_2_0_section_with_breaking_changes_for_each_package() {
    let text = shown("CHANGELOG.md");
    let section = text.split("## 0.2.0").nth(1).expect("no 0.2.0 section");
    let section = section.split("\n## ").next().unwrap();
    for name in [
        "Rust",
        "C library",
        "Python",
        "JavaScript",
        "Go",
        "Perl",
        "MATLAB",
        "Excel",
        "Ada",
        "R",
        "Fortran",
        "COBOL",
    ] {
        assert!(
            section.contains(&format!("### {name}")) || section.contains(&format!("### {name} ")),
            "{name}"
        );
    }
    assert_eq!(section.matches("Breaking changes:").count(), 12);
}
