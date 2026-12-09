//! README.md is the crate page on crates.io: check its order and that it holds no repository-work text.

const README: &str = include_str!("../README.md");

fn heading(name: &str) -> Option<usize> {
    README
        .lines()
        .scan(0usize, |offset, line| {
            let start = *offset;
            *offset += line.len() + 1;
            Some((start, line))
        })
        .find(|(_, line)| line.trim_end() == name)
        .map(|(start, _)| start)
}

// Given the README, when its first line is read, then it is the crate name heading.
#[test]
fn first_line_is_crate_name() {
    assert_eq!(README.lines().next(), Some("# ricemath-roots"));
}

// Given the README, when its first paragraph is read, then it describes what the crate calculates.
#[test]
fn introduction_follows_title() {
    let intro = README
        .lines()
        .skip(1)
        .find(|line| !line.trim().is_empty())
        .expect("introduction paragraph");
    assert!(
        !intro.starts_with('#'),
        "an introduction comes before any section"
    );
    assert!(
        intro.contains("root"),
        "introduction names what the crate finds"
    );
}

// Given the README, when the main headings are found, then Install, Example and Citations come in order.
#[test]
fn main_headings_in_order() {
    let install = heading("## Install").expect("## Install");
    let example = heading("## Example").expect("## Example");
    let citations = heading("## Citations and licence").expect("## Citations and licence");
    assert!(install < example && example < citations);
    let install_text = &README[install..example];
    assert!(install_text.contains("cargo add ricemath-roots"));
    assert!(install_text.contains("ricemath-roots = \"0.1\""));
    if let Some(other) = heading("## Other languages") {
        assert!(example < other, "## Other languages comes after ## Example");
    }
}

// Given the README, when it is searched, then no repository-work or publish-state text occurs.
#[test]
fn no_repository_work_text() {
    for banned in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(
            !README.contains(banned),
            "README.md must not contain {banned:?}"
        );
    }
}

// Given the README, when Other languages is read, then each language has a header, a status and a link.
#[test]
fn each_language_has_status_and_link() {
    let other = heading("## Other languages").expect("## Other languages");
    let section = &README[other..];
    let section = section[3..]
        .find("\n## ")
        .map_or(section, |end| &section[..end + 3]);
    let mut last = 0;
    for (name, doc) in [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
        ("### Ada", "docs/ada.md"),
    ] {
        let at = section
            .find(&format!("\n{name}\n"))
            .unwrap_or_else(|| panic!("missing {name}"));
        assert!(at > last, "{name} is out of order");
        last = at;
        let body = section[at + name.len() + 2..]
            .split("\n#")
            .next()
            .unwrap_or_default();
        assert!(
            body.contains("Status: complete, not yet published.")
                || body.contains("Status: partial."),
            "{name} needs a status"
        );
        assert!(
            body.contains(&format!("]({doc})")),
            "{name} needs a link to {doc}"
        );
    }
}
