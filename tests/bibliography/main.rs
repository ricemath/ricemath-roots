//! Tests of `tools/bibliography.py`: each failure of `--check` on a small sample tree.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

fn run(root: &Path, mode: &str) -> (bool, String) {
    let tool = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/bibliography.py");
    let out = Command::new("python3")
        .arg("-I")
        .arg(tool)
        .arg(mode)
        .arg("--root")
        .arg(root)
        .output()
        .expect("python3 runs");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

/// A fresh copy of the sample after `--write`, in its own folder.
fn sample(name: &str) -> PathBuf {
    let root =
        std::env::temp_dir().join(format!("bibliography-test-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    copy_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/bibliography/sample"),
        &root,
    );
    let (ok, text) = run(&root, "--write");
    assert!(ok, "write failed: {text}");
    root
}

fn edit(root: &Path, file: &str, from: &str, to: &str) {
    let path = root.join(file);
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains(from), "{file} has no {from}");
    fs::write(path, text.replacen(from, to, 1)).unwrap();
}

fn append(root: &Path, file: &str, text: &str) {
    let path = root.join(file);
    let old = fs::read_to_string(&path).unwrap_or_default();
    fs::write(path, old + text).unwrap();
}

/// Given the sample, when the check runs after `--write`, then it fails nothing; after the change it
/// fails and the output holds `expect`.
fn fails_with(name: &str, change: impl Fn(&Path), expect: &str) {
    let tools = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools");
    if !tools.is_dir() {
        println!("SKIP: tools/ is not present in this crate package");
        return;
    }
    assert!(
        tools.join("bibliography.py").is_file(),
        "tools/ exists but tools/bibliography.py is absent"
    );
    let root = sample(name);
    assert!(run(&root, "--check").0, "the sample is not clean");
    change(&root);
    let (ok, text) = run(&root, "--check");
    assert!(!ok, "{name}: the check passed");
    assert!(
        text.contains(expect),
        "{name}: output lacks {expect:?}: {text}"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_new_public_function_without_an_entry_fails_and_is_named() {
    fails_with(
        "new-fn",
        |r| append(r, "src/lib.rs", "\n/// Gamma.\npub fn gamma() {}\n"),
        "gamma: no entry",
    );
}

#[test]
fn an_incomplete_function_outside_the_gap_list_fails() {
    fails_with(
        "not-listed",
        |r| fs::write(r.join("docs/missing-citations.txt"), "").unwrap(),
        "beta: not complete",
    );
}

#[test]
fn a_gap_name_outside_first_gaps_fails() {
    fails_with(
        "new-gap",
        |r| {
            append(r, "src/lib.rs", "\n/// Gamma.\npub fn gamma() {}\n");
            append(r, "docs/missing-citations.txt", "gamma\tnew\n");
        },
        "gamma: in missing-citations.txt but not in first-gaps.txt",
    );
}

#[test]
fn a_complete_function_in_the_gap_list_fails() {
    fails_with(
        "complete-gap",
        |r| {
            append(r, "docs/missing-citations.txt", "alpha\tlate\n");
            append(r, "docs/bibliography/first-gaps.txt", "alpha\n");
        },
        "alpha: complete but still in missing-citations.txt",
    );
}

#[test]
fn a_name_that_is_not_in_src_fails() {
    fails_with(
        "no-such-fn",
        |r| {
            append(
                r,
                "docs/bibliography/functions.toml",
                "\n[\"delta\"]\nkind = \"definition\"\nmethod = \"docs/methods/m.md#alpha\"\n",
            );
        },
        "delta: entry names no public function",
    );
}

#[test]
fn a_ref_that_names_no_work_fails() {
    fails_with(
        "no-work",
        |r| {
            edit(
                r,
                "docs/bibliography/functions.toml",
                "work = \"smith2000\"",
                "work = \"jones1999\"",
            );
        },
        "ref names no work",
    );
}

#[test]
fn a_via_ref_without_via_fails() {
    fails_with(
        "no-via",
        |r| {
            edit(
                r,
                "docs/bibliography/functions.toml",
                "read = \"direct\"",
                "read = \"via\"",
            );
        },
        "needs `via`",
    );
}

#[test]
fn a_missing_heading_fails() {
    fails_with(
        "no-heading",
        |r| {
            edit(
                r,
                "docs/bibliography/functions.toml",
                "m.md#alpha",
                "m.md#nothing",
            );
        },
        "method section",
    );
}

#[test]
fn a_direct_ref_without_a_locator_fails() {
    fails_with(
        "no-locator",
        |r| {
            edit(
                r,
                "docs/bibliography/functions.toml",
                "locator = \"p. 1\", ",
                "",
            );
        },
        "needs a locator",
    );
}

#[test]
fn a_written_file_that_differs_fails() {
    fails_with(
        "stale",
        |r| {
            edit(
                r,
                "src/lib.rs",
                "/// # References",
                "/// # References\n/// hand edit",
            );
        },
        "src/lib.rs: differs",
    );
}

/// Given edited release-only files, when `--check` runs, then it rewrites them without a fault.
#[test]
fn a_made_file_is_rewritten_without_comparison() {
    let root = sample("made");
    let bib = fs::read_to_string(root.join("docs/bibliography/works.bib")).unwrap();
    let page = fs::read_to_string(root.join("docs/pages/bibliography.md")).unwrap();
    append(&root, "docs/bibliography/works.bib", "% hand edit\n");
    append(&root, "docs/pages/bibliography.md", "hand edit\n");
    assert!(run(&root, "--check").0);
    assert_eq!(
        fs::read_to_string(root.join("docs/bibliography/works.bib")).unwrap(),
        bib
    );
    assert_eq!(
        fs::read_to_string(root.join("docs/pages/bibliography.md")).unwrap(),
        page
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_spec_that_reads_more_than_the_register_fails() {
    fails_with(
        "spec-read",
        |r| {
            fs::create_dir_all(r.join("spec")).unwrap();
            fs::write(r.join("spec/x.yaml"), "citations:\n  - source: \"Smith\"\n    work: smith2000\n    locator: \"p. 1\"\n    read: direct\n").unwrap();
            edit(
                r,
                "docs/bibliography/functions.toml",
                "locator = \"p. 1\", read = \"direct\"",
                "locator = \"p. 1\", read = \"none\"",
            );
        },
        "x.yaml: citation of smith2000",
    );
}
