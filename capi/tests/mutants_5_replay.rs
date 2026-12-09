//! Pins the fact that makes the missed mutants of `tests/common/replay.rs` equivalent in the C
//! library package (see `docs/mutants/capi-5-replay.md`).
//!
//! `read_fixture` builds its path from `env!("CARGO_MANIFEST_DIR")`, which is `capi/` in this
//! package. While `capi/tests/fixtures/` does not exist, its assertion always fails, and no
//! line after it can run here. If that folder is added, these tests fail, and the list of
//! equivalent mutants must be made again.

use std::path::{Path, PathBuf};

/// The fixture folder that `read_fixture` reads when this package compiles it.
fn package_fixtures() -> PathBuf {
    [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures"]
        .iter()
        .collect()
}

#[test]
fn the_c_library_package_has_no_fixture_folder() {
    let dir = package_fixtures();
    assert!(!dir.exists(), "{} exists", dir.display());
    for name in ["problems.tsv", "problems_f32.tsv"] {
        let file = dir.join(name);
        assert!(
            std::fs::read_to_string(&file).is_err(),
            "{} can be read",
            file.display()
        );
    }
}

#[test]
fn the_core_crate_fixtures_exist_so_its_tests_run_the_replay_checks() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let parent = manifest.parent();
    assert!(parent.is_some(), "no parent of {}", manifest.display());
    let Some(root) = parent else {
        return;
    };
    for name in ["problems.tsv", "problems_f32.tsv"] {
        let file = root.join("tests").join("fixtures").join(name);
        assert!(file.is_file(), "{} is missing", file.display());
    }
}
