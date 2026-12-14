//! Offline contract checks for the C archive release workflow.
use core::error::Error;
use std::{fs, path::Path};

const GUARD: &str = "if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";
const TARGETS: [&str; 5] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
];

fn read(path: &str) -> Result<String, Box<dyn Error>> {
    Ok(fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(path),
    )?)
}

// This intentionally checks the workflow's fixed layout without a YAML dependency.
fn valid(workflow: &str) -> bool {
    let Some((build, release)) = workflow.split_once("\n  release:\n") else {
        return false;
    };
    let Some((_, triggers)) = build.split_once("\non:\n") else {
        return false;
    };
    let triggers = triggers.split("\npermissions:").next().unwrap_or_default();
    let pins: Vec<_> = workflow
        .lines()
        .filter_map(|line| line.split_once("uses:"))
        .collect();
    let pinned = !pins.is_empty()
        && pins.iter().all(|(_, action)| {
            action
                .split_whitespace()
                .next()
                .and_then(|word| word.split_once('@'))
                .is_some_and(|(_, sha)| {
                    sha.len() == 40 && sha.bytes().all(|byte| byte.is_ascii_hexdigit())
                })
        });
    triggers.contains("push:")
        && triggers.contains("tags: ['v*', 'c-v*']")
        && triggers.contains("workflow_dispatch:")
        && build.contains("\npermissions:\n  contents: read\n")
        && build.contains("fail-fast: false")
        && TARGETS.iter().all(|target| build.contains(target))
        && pinned
        && !build.contains("gh release")
        && release.lines().any(|line| line == format!("    {GUARD}"))
        && release.contains("needs: build")
        && release.contains("permissions:\n      contents: write")
        && release.contains("sha256sum *.tar.gz *.zip > SHA256SUMS.txt")
        && release.contains("sha256sum -c SHA256SUMS.txt")
        && release.contains("gh release upload")
        && release.contains("GH_TOKEN: ${{ secrets.GITHUB_TOKEN }}")
}

#[test]
fn c_release_workflow_contract() -> Result<(), Box<dyn Error>> {
    // Given the workflow, when checked, then all platforms and publication guards exist.
    assert!(valid(&read(".github/workflows/c-release.yml")?));
    Ok(())
}

#[test]
fn rejects_manual_publication_and_unpinned_actions() -> Result<(), Box<dyn Error>> {
    let workflow = read(".github/workflows/c-release.yml")?;
    assert!(valid(&workflow));
    // Given unsafe edits, when checked, then manual publication and floating pins fail.
    for replacement in [
        "if: github.event_name == 'workflow_dispatch'",
        "if: startsWith(github.ref, 'refs/tags/v')",
        "if: github.event_name == 'push' || github.event_name == 'workflow_dispatch'",
    ] {
        assert!(!valid(&workflow.replace(GUARD, replacement)));
    }
    assert!(!valid(&workflow.replace(
        "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        "actions/checkout@v7",
    )));
    Ok(())
}

#[test]
fn c_archive_documentation_contract() -> Result<(), Box<dyn Error>> {
    // Given the C guide, when read, then users can find and verify each archive.
    let docs = read("docs/c-api.md")?;
    for required in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-roots/releases",
        "ricemath-roots-capi-<version>-<target>",
        "sha256sum -c SHA256SUMS.txt",
    ] {
        assert!(docs.contains(required), "missing {required}");
    }
    for target in TARGETS {
        assert!(docs.contains(target), "missing {target}");
    }
    Ok(())
}
