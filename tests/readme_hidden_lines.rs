//! A `rust` block of README.md must not hide a line with rustdoc's `# ` marker.
//!
//! rustdoc hides a line that starts with `# ` (or is `#`) when it runs a doc test, but
//! crates.io and GitHub show that line. A user who copies the block into a new project
//! then gets code that does not compile. This test fails and names the line number.

use std::fs;

#[test]
fn rust_blocks_of_readme_show_every_line() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/README.md");
    let text = fs::read_to_string(path).expect("README.md must be readable");
    let mut in_rust = false;
    let mut hidden = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            if in_rust {
                in_rust = false;
            } else {
                in_rust = trimmed == "```rust" || trimmed.starts_with("```rust,");
            }
            continue;
        }
        if in_rust && (line.starts_with("# ") || line == "#") {
            hidden.push(index + 1);
        }
    }
    assert!(
        hidden.is_empty(),
        "README.md rust block has hidden line(s) with `# ` at line(s) {hidden:?}; \
         copied code would not compile"
    );
}
