//! Keep the factory-progress block in README.md to one marker pair, placed after the first heading.

use std::fs;
use std::path::Path;

fn readme() -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("README.md"))
        .expect("README.md must be readable")
}

const START: &str = "<!-- factory-progress:start -->";
const END: &str = "<!-- factory-progress:end -->";

#[test]
fn progress_markers_appear_exactly_once_and_in_order() {
    let text = readme();
    assert_eq!(text.matches(START).count(), 1, "one start marker");
    assert_eq!(text.matches(END).count(), 1, "one end marker");
    let s = text.find(START).unwrap();
    let e = text.find(END).unwrap();
    assert!(s < e, "start marker precedes end marker");
}

#[test]
fn progress_block_follows_first_heading() {
    let text = readme();
    let heading = text.find("\n# ").map_or(0, |i| i + 1);
    let first_line_end = text[heading..].find('\n').unwrap() + heading;
    let s = text.find(START).unwrap();
    assert!(
        s > first_line_end,
        "progress block sits after the first heading"
    );
}

#[test]
fn progress_block_has_supplied_counts_and_lanes() {
    let text = readme();
    let s = text.find(START).unwrap();
    let e = text.find(END).unwrap();
    let block = &text[s..e];
    assert!(block.contains("Commits main..dev-003: 93"));
    assert!(block.contains("Commits to the 500 close: 407"));
    assert!(block.contains("| 118 | 3 | 0 | 2 |"));
    assert!(block.contains("- `ROOTS-CAPI-MUTANTS-1-CAPI-MOD`"));
    assert!(block.contains("- `ROOTS-MUTANTS-9-FLOAT`"));
    assert!(!block.contains("ROOTS-CORE-0-VENDOR-IMPORT-NUM-CORE"));
}
