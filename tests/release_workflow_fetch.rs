//! Offline contract check: the release workflow fetches the crates of each Cargo.lock before tests.
//!
//! The workflow is read at run time from the repository. The crate package does not carry `.github/`,
//! so in an unpacked package the checks have no file to read and return without asserting.

use std::path::PathBuf;

// Returns the text of the release workflow, or None when the repository's workflow folder is absent
// (an unpacked crate package).
fn release_workflow() -> Option<String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".github/workflows/release.yml");
    if !PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join(".github")
        .exists()
    {
        eprintln!("skipping workflow checks: .github is absent from this package");
        return None;
    }
    Some(std::fs::read_to_string(&path).expect("release.yml is readable"))
}

// Given the check job, when read, then a step fetches the crates of each tracked Cargo.lock
// before the step that runs cargo test.
#[test]
fn check_job_fetches_crates_of_each_cargo_lock_before_test() {
    let Some(workflow) = release_workflow() else {
        return;
    };
    let (_, check) = workflow
        .split_once("\n  check:\n")
        .expect("check job exists");
    let check = check
        .split_once("\n  publish-crate:\n")
        .map_or(check, |(before, _)| before);
    let test_at = check.find("cargo test").expect("check job runs cargo test");
    let before_test = &check[..test_at];
    assert!(before_test.contains("git ls-files -- 'Cargo.lock' '*/Cargo.lock'"));
    assert!(before_test.contains("cargo fetch --locked"));
    assert!(before_test.contains("cd \"$(dirname \"$lock\")\""));
}

// Given the check job, when read, then the bare root-only fetch line is gone.
#[test]
fn check_job_has_no_root_only_fetch() {
    let Some(workflow) = release_workflow() else {
        return;
    };
    assert!(!workflow.contains("- run: cargo fetch --locked\n"));
}
