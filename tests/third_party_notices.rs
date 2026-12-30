//! NOTICE carries the licence texts of the compiled crates; the copies in the packages equal it.

use std::fs;
use std::path::Path;
use std::process::Command;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const MARK: &str = "==== Licence texts of the code that compiled packages contain ====";

fn read(rel: &str) -> String {
    fs::read_to_string(Path::new(ROOT).join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

// Given the root NOTICE, when it is read, then it has the section of the licence texts.
#[test]
fn notice_has_licence_text_section() {
    let notice = read("NOTICE");
    assert!(notice.contains(MARK), "NOTICE lacks the section mark");
    assert!(
        notice.contains("---- libm 0.2.16 (MIT) ----"),
        "libm section missing"
    );
}

// Given the first part of NOTICE, when the libm entry is read, then its licence is MIT only.
#[test]
fn libm_is_listed_as_mit_only() {
    let notice = read("NOTICE");
    let head = notice.split(MARK).next().unwrap_or("");
    let entry = head.split("3. libm").nth(1).unwrap_or("");
    assert!(
        entry.starts_with(" (Rust crate), the only dependency, MIT ("),
        "libm entry: {entry}"
    );
    assert!(
        !entry.lines().next().unwrap_or("").contains("OR Apache"),
        "libm must not say OR Apache"
    );
}

// Given the NOTICE check script, when it runs on the tree, then it exits 0 (NOTICE is current).
#[test]
fn notice_is_current_with_the_crates() {
    let status = Command::new("python3")
        .args(["-I", "tools/third_party_notices.py", "--check"])
        .current_dir(ROOT)
        .status()
        .expect("python3 runs");
    assert!(status.success(), "NOTICE is old");
}

// Given the Go folder, when its NOTICE is compared, then it equals the root NOTICE.
#[test]
fn go_notice_equals_root() {
    assert_eq!(read("go/NOTICE"), read("NOTICE"));
}

// Given the workflow files, when the source package job is read, then it runs build_sdist.sh and copies no licence file.
#[test]
fn wheel_copies_notice() {
    let wheels = read(".github/workflows/wheels.yml");
    assert!(wheels.contains("bash tools/python/build_sdist.sh sdist-out"));
    assert!(!wheels.contains("cp LICENSE-MIT"));
    assert!(read("python/.gitignore").contains("/NOTICE"));
}

// Given the workflow files, when they are read, then no job runs maturin sdist directly.
#[test]
fn no_workflow_runs_maturin_sdist_directly() {
    for rel in [
        ".github/workflows/wheels.yml",
        ".github/workflows/platform-wheels.yml",
    ] {
        let Ok(text) = fs::read_to_string(Path::new(ROOT).join(rel)) else {
            continue;
        };
        assert!(
            !text.contains("maturin sdist"),
            "{rel} runs maturin sdist directly"
        );
    }
}
