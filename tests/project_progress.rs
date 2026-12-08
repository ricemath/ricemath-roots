//! README.md is the crate page for users. It must not hold a factory-progress block.

const README: &str = include_str!("../README.md");

// Given the README for users, when it is searched, then no progress marker or progress heading occurs.
#[test]
fn readme_has_no_progress_block() {
    for marker in [
        "<!-- factory-progress:start -->",
        "<!-- factory-progress:end -->",
        "## Factory progress",
    ] {
        assert!(
            !README.contains(marker),
            "README.md must not contain {marker}"
        );
    }
}
