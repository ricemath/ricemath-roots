//! Each function with a section in `docs/pages/functions.md` is in `docs/validation-report.json`
//! or in `NOT_IN_REPORT` with a reason. A name in both gives an error. The README gives the
//! number of functions of the report only as the number that this test counts.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// Functions with a section on the pages and no reference rows. Do not call them checked
/// against reference values on a page. A name here that is in the report gives an error.
const NOT_IN_REPORT: &[(&str, &str)] = &[
    (
        "attach_derivative",
        "checked against closed-form derivatives in tests/implicit.rs, no reference rows",
    ),
    (
        "polynomial_roots_work_len",
        "a size helper: it returns a length and no root",
    ),
    (
        "square_free_part",
        "no reference rows: the fixture holds counts and roots, not the square-free part",
    ),
    (
        "has_multiple_root",
        "no reference rows: the fixture lists the distinct roots, not their multiplicity",
    ),
    (
        "sturm_sequence",
        "no reference rows: the sequence is checked by hand cases in tests/sturm.rs",
    ),
    (
        "sign_changes",
        "a property helper: Descartes bound checked against the fixture, no reference value",
    ),
    (
        "bisect_batch",
        "checked against the scalar solver in tests/batch.rs, no reference rows",
    ),
    (
        "chandrupatla_batch",
        "checked against the scalar solver in tests/batch.rs, no reference rows",
    ),
    (
        "batch_kernel",
        "checked against the scalar solver in tests/batch_kernels.rs, no reference rows",
    ),
    (
        "Options::default",
        "settings: a constructor, no reference rows",
    ),
    (
        "Options::tolerance",
        "settings: a formula checked by tests, no reference rows",
    ),
    (
        "Options::converged",
        "settings: a test of a condition, no reference rows",
    ),
    (
        "Options::validate",
        "settings: input checks, no reference rows",
    ),
];

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
        .unwrap_or_else(|error| panic!("{path}: {error}"))
}

fn documented() -> BTreeSet<String> {
    read("docs/pages/functions.md")
        .lines()
        .filter_map(|l| l.strip_prefix("### "))
        .map(|l| l.trim().to_owned())
        .collect()
}

fn in_report() -> BTreeSet<String> {
    read("docs/validation-report.json")
        .lines()
        .filter_map(|l| l.strip_prefix("{\"solver\":\""))
        .map(|l| {
            let name = l.split('"').next().expect("name");
            name.trim_end_matches("+bisect").to_owned()
        })
        .collect()
}

// Given the documented functions, when the report and the list are read, then each function is
// in the report or in the list with a reason.
#[test]
fn every_documented_function_is_in_the_report_or_the_list() {
    let report = in_report();
    let listed: BTreeSet<_> = NOT_IN_REPORT.iter().map(|(name, _)| *name).collect();
    for name in documented() {
        assert!(
            report.contains(&name) || listed.contains(name.as_str()),
            "{name}: neither in docs/validation-report.json nor in NOT_IN_REPORT"
        );
    }
}

// Given the list, when a name is in the report too, then the test fails; a reason is needed.
#[test]
fn the_list_has_reasons_and_no_name_of_the_report() {
    let report = in_report();
    let documented = documented();
    for (name, reason) in NOT_IN_REPORT {
        assert!(!reason.trim().is_empty(), "{name}: no reason");
        assert!(
            !report.contains(*name),
            "{name}: in the report and in NOT_IN_REPORT"
        );
        assert!(
            documented.contains(*name),
            "{name}: no section in docs/pages/functions.md"
        );
    }
}

// Given the report, when the README names a number of functions, then it is the counted one.
#[test]
fn the_readme_number_of_functions_is_true() {
    let readme = read("README.md");
    let count = in_report().len();
    for line in readme
        .lines()
        .filter(|l| l.contains("functions with reference data"))
    {
        assert!(
            line.contains(&format!("{count} functions with reference data")),
            "README.md: expected {count} functions with reference data: {line}"
        );
    }
}
