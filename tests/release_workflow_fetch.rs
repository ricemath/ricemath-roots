//! Offline contract check: the release workflow fetches the crates of each Cargo.lock before tests.

const WORKFLOW: &str = include_str!("../.github/workflows/release.yml");

// Given the check job, when read, then a step fetches the crates of each tracked Cargo.lock
// before the step that runs cargo test.
#[test]
fn check_job_fetches_crates_of_each_cargo_lock_before_test() {
    let (_, check) = WORKFLOW
        .split_once("\n  check:\n")
        .expect("check job exists");
    let check = check
        .split_once("\n  publish-crate:\n")
        .map_or(check, |(before, _)| before);
    let test_at = check
        .find("cargo test")
        .expect("check job runs cargo test");
    let before_test = &check[..test_at];
    assert!(before_test.contains("git ls-files -- 'Cargo.lock' '*/Cargo.lock'"));
    assert!(before_test.contains("cargo fetch --locked"));
    assert!(before_test.contains("cd \"$(dirname \"$lock\")\""));
}

// Given the check job, when read, then the bare root-only fetch line is gone.
#[test]
fn check_job_has_no_root_only_fetch() {
    assert!(!WORKFLOW.contains("- run: cargo fetch --locked\n"));
}
