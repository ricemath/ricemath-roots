//! Offline check for the C release workflow: a step must make a folder under `target/` before it
//! writes a file into that folder. The shell opens a redirection before the command runs, so a
//! missing folder fails the step on a clean machine.

const WORKFLOW: &str = include_str!("../.github/workflows/c-release.yml");

/// Return the `run:` blocks of a workflow text, in file order (standard library parse).
fn run_blocks(text: &str) -> Vec<String> {
    let lines: Vec<&str> = text.lines().collect();
    let mut blocks = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        let trimmed = line.trim_start();
        let Some(rest) = trimmed.strip_prefix("run:") else {
            i += 1;
            continue;
        };
        let indent = line.len() - trimmed.len();
        let mut body = String::new();
        if rest.trim() != "|" {
            body.push_str(rest.trim());
            body.push('\n');
        }
        i += 1;
        while i < lines.len() {
            let next = lines[i];
            let next_indent = next.len() - next.trim_start().len();
            if !next.trim().is_empty() && next_indent <= indent {
                break;
            }
            body.push_str(next.trim_start());
            body.push('\n');
            i += 1;
        }
        blocks.push(body);
    }
    blocks
}

/// Turn a shell word into a repository-relative path under `target/`, or None.
fn target_path(word: &str) -> Option<String> {
    let word = word.trim_matches(|c| c == '"' || c == '\'');
    let word = word
        .strip_prefix("$PWD/")
        .or_else(|| word.strip_prefix("${PWD}/"))
        .unwrap_or(word);
    let path = word.replace('\\', "/");
    path.starts_with("target/").then_some(path)
}

/// Return the files under `target/` that a line writes (`>`, `>>` and `-o` outputs).
fn written_targets(line: &str) -> Vec<String> {
    let words: Vec<&str> = line.split_whitespace().collect();
    let mut out = Vec::new();
    for (index, word) in words.iter().enumerate() {
        let next = words.get(index + 1).copied();
        if *word == "-o" {
            out.extend(next.and_then(target_path));
        } else if let Some(after) = word.strip_prefix(">>").or_else(|| word.strip_prefix('>')) {
            if after.is_empty() {
                out.extend(next.and_then(target_path));
            } else {
                out.extend(target_path(after));
            }
        }
    }
    out
}

/// Return the folders that a line makes with `mkdir` or PowerShell `New-Item -Path`.
fn made_folders(line: &str) -> Vec<String> {
    let words: Vec<&str> = line.split_whitespace().collect();
    let mut out = Vec::new();
    for (index, word) in words.iter().enumerate() {
        let word = word.trim_matches(|c| c == '"' || c == '\'');
        let candidate = if word == "mkdir" {
            words[index + 1..].iter().find(|w| !w.starts_with('-'))
        } else if word == "-Path" {
            words.get(index + 1)
        } else {
            None
        };
        if let Some(path) =
            candidate.and_then(|w| target_path(w).or_else(|| Some(w.replace('\\', "/"))))
        {
            out.push(path);
        }
    }
    out
}

/// Return every write under `target/` whose folder is not made by this or an earlier step.
/// An empty list means the workflow passes. The second value lists every checked write.
fn check(text: &str) -> (Vec<String>, Vec<String>) {
    let mut made: Vec<String> = Vec::new();
    let mut faults = Vec::new();
    let mut writes = Vec::new();
    for (step, block) in run_blocks(text).iter().enumerate() {
        for line in block.lines() {
            for path in written_targets(line) {
                let parent = path
                    .rsplit_once('/')
                    .map(|(p, _)| p.to_string())
                    .unwrap_or_default();
                writes.push(path.clone());
                if !made.contains(&parent) {
                    faults.push(format!(
                        "run block {step} writes {path} but no step makes {parent}"
                    ));
                }
            }
            for folder in made_folders(line) {
                let mut current = folder.as_str();
                loop {
                    if !made.iter().any(|m| m == current) {
                        made.push(current.to_string());
                    }
                    match current.rsplit_once('/') {
                        Some((parent, _)) => current = parent,
                        None => break,
                    }
                }
            }
        }
    }
    (faults, writes)
}

// Given the C release workflow, when each run step is read in order, then every file it writes
// under target/ is in a folder that an earlier line or step makes.
#[test]
fn c_release_steps_make_target_folder_before_writing() {
    let (faults, writes) = check(WORKFLOW);
    assert!(
        writes.iter().any(|w| w == "target/catalog-baseline.tsv"),
        "baseline write not seen"
    );
    assert!(faults.is_empty(), "{faults:#?}");
}

// Given the workflow without the mkdir line of the baseline step, when checked, then the check fails.
#[test]
fn check_rejects_baseline_write_without_folder() {
    let broken = WORKFLOW.replacen("          mkdir -p target\n", "", 1);
    assert_ne!(broken, WORKFLOW);
    let (faults, _) = check(&broken);
    assert!(
        faults
            .iter()
            .any(|f| f.contains("target/catalog-baseline.tsv")),
        "{faults:#?}"
    );
}
