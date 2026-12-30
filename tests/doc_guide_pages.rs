//! Tests of the repository itself: they read `docs/guide/` and the README, which are not in the
//! crate package. Cargo.toml `include` leaves this file out; `tools/gate.sh` still runs it.

#[test]
fn guide_blocks_match_runnable_tests() {
    let source = include_str!("doc_examples.rs");
    let normalized = source.lines().map(str::trim).collect::<Vec<_>>().join("\n");
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut pages = vec![root.join("README.md")];
    pages.extend(
        std::fs::read_dir(root.join("docs/guide"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "md")),
    );
    for page in pages {
        let guide = std::fs::read_to_string(&page).unwrap();
        let name = page.file_name().unwrap();
        if name != "README.md" && name != "index.md" {
            assert!(guide.lines().count() <= 70);
            assert!(guide.contains("```rust\n"));
        }
        let prefix = if page.file_name().unwrap() == "README.md" {
            "readme_quick_start".to_owned()
        } else {
            page.file_stem()
                .unwrap()
                .to_str()
                .unwrap()
                .replace('-', "_")
        };
        for (i, block) in guide.split("```rust\n").skip(1).enumerate() {
            assert!(block.contains("```"), "unclosed Rust block");
            let body = block.split("```").next().unwrap_or_default();
            let body = body.lines().map(str::trim).collect::<Vec<_>>().join("\n");
            let name = format!("fn {prefix}_block_{}()", i + 1);
            let test = normalized
                .split_once(&name)
                .unwrap_or_else(|| panic!("missing example test: {name}"))
                .1
                .split("#[test]")
                .next()
                .unwrap();
            assert!(
                test.contains(&body),
                "{name} must contain the documented block"
            );
        }
    }
}

// Given the README task groups, when readers open the index, then every group has a guide.
#[test]
fn guide_index_covers_readme_task_groups_and_questions() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let index =
        std::fs::read_to_string(root.join("docs/guide/index.md")).expect("guide index must exist");
    assert!(index.contains("## Which function do I need?"));
    let readme = include_str!("../README.md");
    let groups = readme;
    for target in markdown_link_targets(groups) {
        let Some(page) = target.strip_prefix(&format!("{REPO_URL}docs/guide/")) else {
            continue;
        };
        let page = page.split('#').next().unwrap();
        if page == "index.md" {
            continue;
        }
        assert!(
            index.contains(&format!("({page})")),
            "missing task page: {page}"
        );
    }
    for entry in std::fs::read_dir(root.join("docs/guide")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|ext| ext == "md") {
            let name = path.file_name().unwrap().to_str().unwrap();
            if name != "index.md" {
                assert!(
                    index.contains(&format!("({name})")),
                    "unlisted guide: {name}"
                );
            }
        }
    }
    for name in [
        "bisect",
        "brent",
        "toms748",
        "chandrupatla",
        "itp",
        "ridders",
        "newton",
        "halley",
        "expand_bracket",
    ] {
        assert!(
            index.lines().any(|line| line.starts_with('|')
                && line.contains(&format!("`{name}`"))
                && line.contains("](")),
            "question map must link {name} to a guide"
        );
    }
}

const REPO_URL: &str = "https://github.com/ricemath/ricemath-roots/blob/main/";

fn markdown_link_targets(markdown: &str) -> Vec<&str> {
    markdown
        .split("](")
        .skip(1)
        .map(|tail| tail.split_once(')').expect("closed Markdown link").0)
        .collect()
}

// Given repository documentation, when links are followed, then targets stay in the checkout and exist.
#[test]
fn readme_and_guide_links_resolve() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .canonicalize()
        .unwrap();
    let mut pages = vec![root.join("README.md")];
    pages.extend(
        std::fs::read_dir(root.join("docs/guide"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "md")),
    );
    for page in pages {
        let markdown = std::fs::read_to_string(&page).unwrap();
        for target in markdown_link_targets(&markdown) {
            let target = target.strip_prefix(REPO_URL).unwrap_or(target);
            if target.starts_with("https://justanyone.com")
                || target.starts_with("https://github.com/ricemath/ricemath-roots/issues")
            {
                continue;
            }
            let path = target.split('#').next().unwrap();
            assert!(!path.contains("://"), "unexpected external link: {target}");
            let resolved = if path.is_empty() {
                page.clone()
            } else {
                page.parent().unwrap().join(path)
            };
            let resolved = resolved
                .canonicalize()
                .unwrap_or_else(|err| panic!("{}: broken link {target}: {err}", page.display()));
            assert!(
                resolved.starts_with(&root),
                "link leaves repository: {target}"
            );
        }
    }
}
