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

/// Returns true when `line` starts with `prefix` followed by a non-empty run of ASCII digits.
fn has_count_after(line: &str, prefix: &str) -> bool {
    line.strip_prefix(prefix)
        .is_some_and(|rest| !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit()))
}

#[test]
fn progress_block_has_expected_shape() {
    let text = readme();
    let s = text.find(START).unwrap();
    let e = text.find(END).unwrap();
    let block = &text[s + START.len()..e];
    let lines: Vec<&str> = block.lines().map(str::trim).collect();

    assert!(
        lines.contains(&"## Factory progress"),
        "block has its heading"
    );
    assert!(
        lines.iter().any(|l| l.starts_with("Updated: ")),
        "block has an Updated line"
    );
    assert!(
        lines.contains(&"Development branch: `dev-003`"),
        "block names the development branch"
    );
    assert!(
        lines
            .iter()
            .any(|l| has_count_after(l, "Commits main..dev-003: ")),
        "block has a numeric main..dev-003 commit count"
    );
    assert!(
        lines
            .iter()
            .any(|l| has_count_after(l, "Commits to the 500 close: ")),
        "block has a numeric commits-to-close count"
    );
    assert!(
        lines.contains(&"| Done | Ready | Blocked | In work |"),
        "block has the lane header row"
    );
    let lane_row = lines
        .iter()
        .find(|l| {
            l.starts_with("| ")
                && l.ends_with(" |")
                && l.matches('|').count() == 5
                && l.chars().any(|c| c.is_ascii_digit())
        })
        .expect("block has a numeric lane row");
    let cells: Vec<&str> = lane_row
        .split('|')
        .map(str::trim)
        .filter(|c| !c.is_empty())
        .collect();
    assert_eq!(cells.len(), 4, "lane row has four numeric fields");
    assert!(
        cells
            .iter()
            .all(|c| !c.is_empty() && c.chars().all(|ch| ch.is_ascii_digit())),
        "every lane field is a number"
    );
    assert!(
        lines.contains(&"Last 10 merged tasks:"),
        "block has the merged-tasks section"
    );
    assert!(
        lines.contains(&"In work now:"),
        "block has the in-work section"
    );
    assert!(
        lines.iter().any(|l| l.starts_with("Last cycle close:")),
        "block has the last-cycle line"
    );
}
