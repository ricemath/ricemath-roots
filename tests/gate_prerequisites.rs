//! Regression checks for gate prerequisites before generated repository files are written.

use std::path::Path;
use std::process::Command;

/// Given missing tools and targets, when prerequisite probes run, then each names the missing item.
#[test]
fn prerequisite_regressions_pass_before_generation() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let out = Command::new("bash")
        .args(["tools/gate.sh", "--self-test"])
        .env_remove("SKYBUILD_REVIEW_BASE")
        .current_dir(root)
        .output()
        .expect("run the gate prerequisite self-test");
    assert!(
        out.status.success(),
        "prerequisite self-test failed:\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("gate prerequisite tests passed"));
}
