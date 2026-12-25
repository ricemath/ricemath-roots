//! Coverage of the MATLAB and Octave folder: every C function of the header is in
//! `matlab/+ricemath/+roots` under its MATLAB name, or it has a listed reason.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

const HEADER: &str = "capi/include/ricemath_roots.h";
const FOLDER: &str = "matlab/+ricemath/+roots";

/// C name (without `rm_roots_`) to the MATLAB file name, where the names differ.
const RENAMED: &[(&str, &str)] = &[
    ("cubic", "cubic_roots"),
    ("quadratic", "quadratic_roots"),
    ("polynomial", "polynomial_roots"),
    ("polynomial_errors", "polynomial_root_errors"),
    ("polynomial_work_len", "polynomial_roots_work_len"),
    ("options_default", "default_options"),
];

/// C names with no MATLAB file, each with its reason.
const EXCEPTIONS: &[(&str, &str)] = &[
    (
        "status_name",
        "the status is returned as text by every call",
    ),
    (
        "system_work_len",
        "the MEX gateway sizes the work buffer, so the caller passes none",
    ),
    (
        "system_options_default",
        "the default system options are read by solve_system when no options are given",
    ),
];

/// Names of the C functions declared in the header: `rm_roots_<name>(`.
fn header_names(text: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let mut rest = text;
    while let Some(pos) = rest.find("rm_roots_") {
        rest = &rest[pos + "rm_roots_".len()..];
        let name: String = rest
            .chars()
            .take_while(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '_')
            .collect();
        if rest[name.len()..].starts_with('(') && !name.is_empty() {
            names.insert(name);
        }
    }
    names
}

/// Names of the MATLAB files in the folder, without `.m`.
fn folder_names(dir: &Path) -> BTreeSet<String> {
    fs::read_dir(dir)
        .unwrap_or_else(|error| panic!("{}: unreadable: {error}", dir.display()))
        .filter_map(|entry| {
            let name = entry.ok()?.file_name().into_string().ok()?;
            name.strip_suffix(".m").map(str::to_owned)
        })
        .collect()
}

/// Returns the header names that the folder does not offer and that have no listed reason.
fn missing_in_folder(header: &BTreeSet<String>, folder: &BTreeSet<String>) -> Vec<String> {
    header
        .iter()
        .filter(|name| {
            // Single-precision twins: MATLAB and Octave pass doubles only.
            if name.ends_with("_f32") {
                return false;
            }
            // Detail variants: the error identifier and status of the same call carry the detail.
            let base = name.strip_suffix("_detail").unwrap_or(name);
            if EXCEPTIONS
                .iter()
                .any(|(exempt, _)| *exempt == name.as_str())
            {
                return false;
            }
            let target = RENAMED
                .iter()
                .find(|(c, _)| *c == base)
                .map_or(base, |(_, m)| *m);
            !folder.contains(target)
        })
        .cloned()
        .collect()
}

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
        .unwrap_or_else(|error| panic!("{path}: missing or unreadable file: {error}"))
}

#[test]
fn matlab_folder_has_every_header_function_or_a_reason() {
    // Given the C header and the MATLAB folder, when every header function is compared with
    // the folder, then none is missing (solve_system and solve_system_with_jacobian included).
    let header = header_names(&read(HEADER));
    assert!(header.contains("solve_system"));
    assert!(header.contains("solve_system_with_jacobian"));
    let folder = folder_names(&Path::new(env!("CARGO_MANIFEST_DIR")).join(FOLDER));
    let missing = missing_in_folder(&header, &folder);
    assert!(missing.is_empty(), "MATLAB folder lacks: {missing:?}");
}

#[test]
fn a_folder_without_a_new_function_fails_and_names_it() {
    // Given a copy of the folder without solve_system_with_jacobian, when the coverage check
    // runs, then it reports that name.
    let header = header_names(&read(HEADER));
    let mut folder = folder_names(&Path::new(env!("CARGO_MANIFEST_DIR")).join(FOLDER));
    assert!(folder.remove("solve_system_with_jacobian"));
    let missing = missing_in_folder(&header, &folder);
    assert_eq!(missing, vec!["solve_system_with_jacobian".to_owned()]);
}
