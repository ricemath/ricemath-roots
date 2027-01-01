//! Every public function has plain pins, edge coverage, and a validation-report row.
use std::{collections::BTreeSet, path::Path, process::Command};

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap()
}

fn public_names(dir: &Path, names: &mut BTreeSet<String>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            public_names(&path, names);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            for line in read(&path).lines() {
                let code = line.trim();
                let signature = code
                    .strip_prefix("pub fn ")
                    .or_else(|| code.strip_prefix("pub const fn "));
                if let Some(signature) = signature {
                    let name = signature.split(['<', '(']).next().unwrap().trim();
                    let owner = match (path.file_stem().unwrap().to_str().unwrap(), name) {
                        ("options", _) => "Options::",
                        ("system", "x" | "f") => "SystemRoot::",
                        ("polynomial", "new") => "Complex::",
                        _ => "",
                    };
                    names.insert(format!("{owner}{name}"));
                }
            }
        }
    }
}

fn registered_names(text: &str) -> BTreeSet<String> {
    text.lines()
        .filter_map(|line| line.trim().strip_prefix("[\"")?.strip_suffix("\"]"))
        .map(str::to_string)
        .collect()
}

fn covered(text: &str, name: &str) -> bool {
    let short = name.rsplit("::").next().unwrap();
    text.lines().any(|line| {
        let line = line.split("//").next().unwrap();
        line.match_indices(short).any(|(at, _)| {
            let before = &line[..at];
            let after = &line[at + short.len()..];
            !before.ends_with(|c: char| c.is_alphanumeric() || c == '_')
                && (after.starts_with('(') || after.starts_with("::<"))
        })
    })
}

#[test]
fn every_public_name_has_pins_edges_and_a_report_row() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut names = BTreeSet::new();
    public_names(&root.join("src"), &mut names);
    // A joined file is read through parts.py so this also works in a fresh checkout.
    let joined = Command::new("python3")
        .args([
            "-I",
            "tools/parts.py",
            "--show",
            "docs/bibliography/functions.toml",
        ])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        joined.status.success(),
        "parts.py failed: {:?}",
        joined.stderr
    );
    let mut registry = String::from_utf8(joined.stdout).unwrap();
    // Include every part as well: a missing generated register must never hide names.
    for entry in std::fs::read_dir(root.join("docs/bibliography/functions.d")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|ext| ext == "toml") {
            registry.push_str(&read(&path));
            registry.push('\n');
        }
    }
    names.extend(registered_names(&registry));
    let report = read(&root.join("docs/validation-gaps.tsv"));
    let rows: BTreeSet<_> = report
        .lines()
        .filter_map(|line| line.split_once('\t').map(|(name, _)| name))
        .collect();
    let mut missing = Vec::new();
    for file in ["tests/plain_api.rs", "tests/edge_inputs.rs"] {
        let text = read(&root.join(file));
        for name in &names {
            let exemption = format!("// not here: {name}: ");
            if !covered(&text, name)
                && !text
                    .lines()
                    .any(|line| line.starts_with(&exemption) && line.len() > exemption.len())
            {
                missing.push(format!("{file} lacks {name}"));
            }
        }
    }
    for name in &names {
        if !rows.contains(name.as_str()) {
            missing.push(format!("validation report lacks {name}"));
        }
    }
    assert!(missing.is_empty(), "{}", missing.join("\n"));
}

#[test]
fn names_in_parts_and_missing_calls_cannot_be_hidden() {
    assert!(registered_names("[\"new_api\"]\nkind = \"definition\"\n").contains("new_api"));
    assert!(!covered("use roots::brent; // brent(x)", "brent"));
    assert!(!covered("// brent(x)", "brent"));
    assert!(!covered("other_brent(x)", "brent"));
    assert!(covered("brent(f, a, b, &o);", "brent"));
    assert!(covered("Options::tolerance(&o, x);", "Options::tolerance"));
}
