//! Offline contract checks for the GitHub gate workflow and its setup script.

const CI: &str = include_str!("../.github/workflows/ci.yml");
const SETUP: &str = include_str!("../.github/workflows/gate-setup.sh");
const IMAGE_DIGEST: &str = "ghcr.io/ricemath/ricemath-gate@sha256:228e761ebd0252ddda32759ecacd9cf058e94b2e3def95fdd3ce17352bf61bed";

// Given .github/workflows/ci.yml, when it is read, then the workflow is named gate.
#[test]
fn ci_workflow_is_named_gate() {
    assert!(CI.lines().any(|line| line == "name: gate"));
}

// Given .github/workflows/ci.yml, when it is read, then it runs for pushes to main, dev-* and release/** and for tags.
#[test]
fn ci_workflow_triggers_on_branches_and_tags() {
    assert!(CI.contains("branches: [main, 'dev-*', 'release/**']"));
    assert!(CI.contains("tags: ['**']"));
    assert!(CI.contains("\n  pull_request:"));
}

// Given .github/workflows/ci.yml, when it is read, then its job runs tools/gate.sh in the image with the digest of the task text.
#[test]
fn ci_job_runs_gate_in_pinned_image() {
    assert!(CI.contains(&format!("image: {IMAGE_DIGEST}")));
    assert!(CI.contains("runs-on: ubuntu-24.04"));
    assert!(CI.contains("        run: tools/gate.sh"));
    assert!(CI.contains("bash .github/workflows/gate-setup.sh"));
}

// Given .github/workflows/ci.yml, when it is read, then the checkout is pinned to a full commit id.
#[test]
fn ci_checkout_is_pinned_to_full_commit() {
    assert!(CI.contains("actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1"));
}

// Given .github/workflows/gate-setup.sh, when it is read, then it fetches the crates of every tracked Cargo.lock.
#[test]
fn gate_setup_fetches_every_tracked_lock() {
    assert!(SETUP.contains("git ls-files '*Cargo.lock'"));
    assert!(SETUP.contains("cargo fetch --locked --manifest-path \"$folder/Cargo.toml\""));
}

// Given .github/workflows/gate-setup.sh, when its file mode is read, then it is executable (755).
#[test]
fn gate_setup_is_mode_755() {
    use std::os::unix::fs::PermissionsExt;
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/.github/workflows/gate-setup.sh"
    );
    let mode = std::fs::metadata(path)
        .expect("gate-setup.sh exists")
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o755);
}
