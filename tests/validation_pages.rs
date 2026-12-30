//! Keep the validation pages tied to the specs, measured report, and fixture catalog.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
        .unwrap_or_else(|error| panic!("{path}: missing or unreadable file: {error}"))
}

fn value<'a>(text: &'a str, key: &str) -> &'a str {
    text.lines()
        .find_map(|line| line.trim().strip_prefix(&format!("{key}: ")))
        .unwrap_or_else(|| panic!("missing {key}: line"))
        .trim_matches('"')
}

fn listed_names() -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for line in read("docs/validation/README.md").lines() {
        let Some(link) = line.strip_prefix("| [") else {
            continue;
        };
        let (name, target) = link.split_once("](").expect("README table link");
        assert_eq!(
            target,
            format!("{name}.md) |"),
            "docs/validation/README.md: expected line | [{name}]({name}.md) |"
        );
        assert!(
            names.insert(name.to_owned()),
            "docs/validation/README.md: duplicate page {name}"
        );
    }
    names
}

fn specs() -> Vec<String> {
    let mut paths: Vec<_> = fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("spec"))
        .expect("spec directory")
        .map(|entry| entry.expect("spec entry").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "yaml"))
        .collect();
    paths.sort();
    paths
        .iter()
        .map(|path| fs::read_to_string(path).expect("spec text"))
        .collect()
}

// Page coverage follows the index while documentation is added in separate rows.
fn listed_specs() -> Vec<String> {
    let names = listed_names();
    specs()
        .into_iter()
        .filter(|spec| names.contains(value(spec, "name")))
        .collect()
}

// A helper spec (line `kind: helper`) is not a solver: it solves no fixture rows, so it has no
// report lines, and its root export is named by its `export:` line.
fn is_helper(spec: &str) -> bool {
    spec.lines().any(|line| line.trim() == "kind: helper")
}

fn export_name(spec: &str) -> &str {
    if is_helper(spec) {
        value(spec, "export")
    } else {
        value(spec, "name")
    }
}

fn helper_names() -> BTreeSet<String> {
    specs()
        .iter()
        .filter(|spec| is_helper(spec))
        .map(|spec| value(spec, "name").to_owned())
        .collect()
}

fn page_path(name: &str) -> String {
    format!("docs/validation/{name}.md")
}

fn require_line(page: &str, text: &str, line: &str) {
    assert!(
        text.lines().any(|actual| actual == line),
        "{page}: missing line {line}"
    );
}

fn section<'a>(page: &str, text: &'a str, heading: &str) -> &'a str {
    let marker = format!("## {heading}\n");
    text.split_once(&marker)
        .unwrap_or_else(|| panic!("{page}: missing line {}", marker.trim_end()))
        .1
        .split("\n## ")
        .next()
        .expect("section body")
        .trim()
}

fn citation_lines(spec: &str) -> Vec<String> {
    spec.split_once("citations:\n")
        .expect("citations")
        .1
        .split("validation:\n")
        .next()
        .expect("citation block")
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let line = line.trim().trim_start_matches("- ");
            let (key, text) = line.split_once(": ").expect("citation field");
            format!("- {key}: {}", text.trim_matches('"'))
        })
        .collect()
}

fn route_lines(spec: &str) -> Vec<String> {
    spec.split("  - route: ")
        .skip(1)
        .map(|block| {
            let route = block.lines().next().expect("route letter");
            let kind = match route {
                "O" => "high-precision oracle",
                "X" => "cross-implementation",
                "P" => "property of the result",
                _ => panic!("unknown route {route}"),
            };
            let test = value(block, "test");
            assert!(
                Path::new(env!("CARGO_MANIFEST_DIR")).join(test).is_file(),
                "{test}: missing route test file"
            );
            format!("- {route} ({kind}): {} — `{test}`.", value(block, "what"))
        })
        .collect()
}

// Parse only the report's JSON objects; split fields outside strings and nested objects.
// Values stay as text so no dependency or numerical round trip changes their meaning.
fn object(text: &str) -> BTreeMap<&str, &str> {
    let body = text
        .trim()
        .trim_end_matches(',')
        .strip_prefix('{')
        .and_then(|s| s.strip_suffix('}'))
        .expect("report object");
    let (mut depth, mut quoted, mut escaped, mut start) = (0, false, false, 0);
    let mut fields = BTreeMap::new();
    for (index, byte) in body.bytes().chain(core::iter::once(b',')).enumerate() {
        if escaped {
            escaped = false;
            continue;
        }
        if quoted && byte == b'\\' {
            escaped = true;
            continue;
        }
        if byte == b'"' {
            quoted = !quoted;
        }
        if quoted {
            continue;
        }
        match byte {
            b'{' => depth += 1,
            b'}' => depth -= 1,
            b',' if depth == 0 => {
                let (key, val) = body[start..index].split_once(':').expect("report field");
                assert!(
                    fields
                        .insert(key.trim().trim_matches('"'), val.trim())
                        .is_none(),
                    "duplicate report key {key}"
                );
                start = index + 1;
            }
            _ => {}
        }
    }
    assert!(!quoted && depth == 0, "unclosed report object");
    fields
}

fn report() -> Vec<BTreeMap<String, String>> {
    read("docs/validation-report.json")
        .lines()
        .filter(|line| line.starts_with('{'))
        .map(|line| {
            object(line)
                .into_iter()
                .map(|(key, val)| (key.to_owned(), val.to_owned()))
                .collect()
        })
        .collect()
}

fn solver(entry: &BTreeMap<String, String>) -> String {
    entry["solver"]
        .trim_matches('"')
        .trim_end_matches("+bisect")
        .to_owned()
}

#[test]
fn every_solver_spec_is_listed() {
    // Given the solver specs, when reading the index, then every solver is listed.
    let names = listed_names();
    for spec in specs() {
        let name = value(&spec, "name");
        assert!(
            names.contains(name),
            "docs/validation/README.md: missing validation page entry for {name}"
        );
    }
}

#[test]
fn every_solver_has_a_page() {
    let specs = specs();
    let names: BTreeSet<_> = specs.iter().map(|spec| value(spec, "name")).collect();
    // The system solvers are reached by the path `system::`; language bindings come later.
    let exported: BTreeSet<_> = specs
        .iter()
        .filter(|spec| value(spec, "module") != "system")
        .map(|spec| export_name(spec))
        .collect();
    let lib = read("src/lib.rs");
    let exports: BTreeSet<_> = lib
        .lines()
        .filter_map(|line| line.strip_prefix("pub use "))
        .flat_map(|line| {
            line.split_once("::")
                .expect("re-export")
                .1
                .trim_end_matches(';')
                .trim_matches(['{', '}'])
                .split(',')
                .map(str::trim)
        })
        .filter(|name| name.starts_with(char::is_lowercase))
        .collect();
    for spec in listed_specs() {
        let name = value(&spec, "name");
        let path = page_path(name);
        let page = read(&path);
        require_line(&path, &page, &format!("# {name}"));
        let mut previous = 0;
        for heading in [
            "# ".to_owned() + name,
            "## Where this comes from".into(),
            "## How we know it is right".into(),
            "## Measured".into(),
        ] {
            let position = page
                .find(&heading)
                .unwrap_or_else(|| panic!("{path}: missing line {heading}"));
            assert!(
                position >= previous,
                "{path}: section out of order: {heading}"
            );
            previous = position + heading.len();
        }
        require_line(&path, &page, value(&spec, "signature"));
    }
    assert_eq!(
        exported, exports,
        "docs/validation/: spec names must match function re-exports"
    );
    for name in listed_names() {
        assert!(
            names.contains(name.as_str()),
            "{}: missing spec for listed solver {name}",
            page_path(&name)
        );
    }
}

#[test]
fn citations_are_copied() {
    for spec in listed_specs() {
        let path = page_path(value(&spec, "name"));
        let page = read(&path);
        let actual = section(&path, &page, "Where this comes from");
        let expected = citation_lines(&spec);
        for line in &expected {
            require_line(&path, actual, line);
        }
        assert_eq!(
            actual,
            expected.join("\n"),
            "{path}: citation lines must contain only spec sources and fields"
        );
    }
}

#[test]
fn routes_are_listed() {
    for spec in listed_specs() {
        let path = page_path(value(&spec, "name"));
        let page = read(&path);
        for line in route_lines(&spec) {
            require_line(
                &path,
                section(&path, &page, "How we know it is right"),
                &line,
            );
        }
    }
}

#[test]
fn counts_and_errors_match_the_report() {
    let entries = report();
    let mut seen = BTreeSet::new();
    let names: BTreeSet<_> = listed_names()
        .difference(&helper_names())
        .cloned()
        .collect();
    for entry in entries
        .iter()
        .filter(|entry| names.contains(&solver(entry)))
    {
        let name = solver(entry);
        let path = page_path(&name);
        let page = read(&path);
        let measured = section(&path, &page, "Measured");
        let ty = entry["type"].trim_matches('"');
        assert!(
            seen.insert((name, ty)),
            "{path}: duplicate report type {ty}"
        );
        for header in [
            "| type | rows | skipped | evaluations |",
            "| type | route | worst row | error | tolerance | error / tolerance |",
        ] {
            require_line(&path, measured, header);
        }
        require_line(
            &path,
            measured,
            &format!(
                "| {ty} | {} | {} | {} |",
                entry["rows"], entry["skipped"], entry["evaluations"]
            ),
        );
        for (key, val) in entry.iter().filter(|(_, val)| val.starts_with('{')) {
            assert!(
                ["O", "X_brentq", "X_toms748", "P"].contains(&key.as_str()),
                "{path}: unknown route {key}"
            );
            let route = object(val);
            let error: f64 = route["error"].parse().expect("error number");
            let tolerance: f64 = route["tolerance"].parse().expect("tolerance number");
            let ratio = error / tolerance;
            assert!(ratio <= 1.0, "{path}: {ty} {key}: error exceeds tolerance");
            require_line(
                &path,
                measured,
                &format!(
                    "| {ty} | {key} | {} | {error:.3e} | {tolerance:.3e} | {ratio:.3} |",
                    route["row"].trim_matches('"')
                ),
            );
        }
    }
    for spec in listed_specs().iter().filter(|spec| !is_helper(spec)) {
        for ty in ["f32", "f64"] {
            let name = value(spec, "name");
            assert!(
                seen.contains(&(name.to_owned(), ty)),
                "{}: missing report line for {ty}",
                page_path(name)
            );
        }
    }
}

#[test]
fn row_counts_match_the_fixtures() {
    let manifest = read("tests/fixtures/MANIFEST");
    let names: BTreeSet<_> = listed_names()
        .difference(&helper_names())
        .cloned()
        .collect();
    for entry in report()
        .iter()
        .filter(|entry| names.contains(&solver(entry)))
    {
        let path = page_path(&solver(entry));
        let fixture = match entry["type"].as_str() {
            "\"f64\"" => "tests/fixtures/problems.tsv",
            "\"f32\"" => "tests/fixtures/problems_f32.tsv",
            ty => panic!("{path}: unknown report type {ty}"),
        };
        let manifest_count: usize = manifest
            .lines()
            .filter(|line| !line.starts_with('#'))
            .find_map(|line| {
                let fields: Vec<_> = line.split_whitespace().collect();
                (fields.get(2) == Some(&fixture))
                    .then(|| fields[1].parse().expect("manifest row count"))
            })
            .unwrap_or_else(|| panic!("{path}: missing MANIFEST line for {fixture}"));
        let actual = read(fixture)
            .lines()
            .filter(|line| !line.is_empty() && !line.starts_with('#') && !line.starts_with("id\t"))
            .count();
        let rows: usize = entry["rows"].parse().expect("rows");
        let skipped: usize = entry["skipped"].parse().expect("skipped");
        assert_eq!(
            actual, manifest_count,
            "{path}: {fixture}: MANIFEST row count differs"
        );
        assert_eq!(
            rows + skipped,
            actual,
            "{path}: missing line with rows + skipped = {actual} for {fixture}"
        );
    }
}
