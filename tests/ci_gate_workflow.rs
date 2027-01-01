//! Offline contract checks for the GitHub gate workflow and its setup script.
//!
//! The files are read at run time from the repository. The crate package does not carry `.github/`
//! (Cargo.toml excludes the repository's own tests from the package), so in an unpacked package the
//! checks have no file to read and return without asserting. tools/gate.sh runs them on the repository.

use std::path::PathBuf;

const IMAGE_DIGEST: &str = "ghcr.io/ricemath/ricemath-gate@sha256:228e761ebd0252ddda32759ecacd9cf058e94b2e3def95fdd3ce17352bf61bed";

// Returns the text of a repository file, or None when the repository's workflow folder is absent
// (an unpacked crate package).
fn repo_file(relative: &str) -> Option<String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(relative);
    if !PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join(".github")
        .exists()
    {
        eprintln!("skipping workflow checks: .github is absent from this package");
        return None;
    }
    Some(std::fs::read_to_string(&path).expect("repository file is readable"))
}

// Given .github/workflows/ci.yml, when it is read, then the workflow is named gate.
#[test]
fn ci_workflow_is_named_gate() {
    let Some(ci) = repo_file(".github/workflows/ci.yml") else {
        return;
    };
    assert!(ci.lines().any(|line| line == "name: gate"));
}

// Given .github/workflows/ci.yml, when it is read, then it runs for pushes to main, dev-* and release/** and for tags.
#[test]
fn ci_workflow_triggers_on_branches_and_tags() {
    let Some(ci) = repo_file(".github/workflows/ci.yml") else {
        return;
    };
    assert!(ci.contains("branches: [main, 'dev-*', 'release/**']"));
    assert!(ci.contains("tags: ['**']"));
    assert!(ci.contains("\n  pull_request:"));
}

// Given .github/workflows/ci.yml, when it is read, then its job runs tools/gate.sh in the image with the digest of the task text.
#[test]
fn ci_job_runs_gate_in_pinned_image() {
    let Some(ci) = repo_file(".github/workflows/ci.yml") else {
        return;
    };
    assert!(ci.contains(&format!("image: {IMAGE_DIGEST}")));
    assert!(ci.contains("runs-on: ubuntu-24.04"));
    assert!(ci.contains("        run: tools/gate.sh"));
    assert!(ci.contains("bash .github/workflows/gate-setup.sh"));
}

// Given .github/workflows/ci.yml, when it is read, then the checkout is pinned to a full commit id.
#[test]
fn ci_checkout_is_pinned_to_full_commit() {
    let Some(ci) = repo_file(".github/workflows/ci.yml") else {
        return;
    };
    assert!(ci.contains("actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1"));
}

// Given .github/workflows/gate-setup.sh, when it is read, then it fetches the crates of every tracked Cargo.lock.
#[test]
fn gate_setup_fetches_every_tracked_lock() {
    let Some(setup) = repo_file(".github/workflows/gate-setup.sh") else {
        return;
    };
    assert!(setup.contains("git ls-files '*Cargo.lock'"));
    assert!(setup.contains("cargo fetch --locked --manifest-path \"$folder/Cargo.toml\""));
}

// Given .github/workflows/gate-setup.sh, when its tracked file mode is read, then it is executable (755).
// The mode is read from the git index, because a checkout gives the file the mode the index records.
#[test]
fn gate_setup_is_mode_755() {
    if repo_file(".github/workflows/gate-setup.sh").is_none() {
        return;
    }
    let output = std::process::Command::new("git")
        .args(["ls-files", "-s", "--", ".github/workflows/gate-setup.sh"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("git runs");
    let listing = String::from_utf8(output.stdout).expect("utf-8 listing");
    let mode = listing.split_whitespace().next().expect("file is tracked");
    assert_eq!(mode, "100755");
}
