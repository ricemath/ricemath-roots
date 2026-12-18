//! Offline contract checks for the crates.io release workflow (trusted publishing form).

const WORKFLOW: &str = include_str!("../.github/workflows/release.yml");
const AUTH_ACTION: &str =
    "rust-lang/crates-io-auth-action@3268eb413133e2960fa4ae0e963ca76380c54cd9";

// Given the workflow, when read, then it never uses the stored organisation token.
#[test]
fn release_workflow_uses_no_stored_token() {
    assert!(!WORKFLOW.contains("secrets.CARGO_REGISTRY_TOKEN"));
    assert!(!WORKFLOW.contains("secrets."));
}

// Given the workflow, when read, then no job runs tools/gate.sh.
#[test]
fn release_workflow_does_not_run_gate() {
    assert!(!WORKFLOW.contains("tools/gate.sh"));
}

// Given the workflow, when read, then publish-crate gets its token from the pinned auth action.
#[test]
fn publish_crate_uses_pinned_trusted_publishing() {
    let (_, publish) = WORKFLOW
        .split_once("\n  publish-crate:\n")
        .expect("publish-crate job exists");
    assert!(publish.starts_with("    needs: check\n"));
    assert!(publish.contains("\n    if: startsWith(github.ref, 'refs/tags/v')\n"));
    assert!(publish.contains("\n    environment: crates-io\n"));
    assert!(publish.contains("\n      id-token: write\n"));
    assert!(publish.contains(&format!("uses: {AUTH_ACTION} # v1.0.6")));
    assert!(publish.contains("CARGO_REGISTRY_TOKEN: ${{ steps.auth.outputs.token }}"));
}

// Given the workflow, when read, then a manual start runs check only.
#[test]
fn manual_start_runs_check_only() {
    let (head, _) = WORKFLOW
        .split_once("\n  check:\n")
        .expect("check job exists");
    assert!(head.contains("\n  workflow_dispatch:"));
    let (_, publish) = WORKFLOW
        .split_once("\n  publish-crate:\n")
        .expect("publish-crate job exists");
    assert!(publish.contains("startsWith(github.ref, 'refs/tags/v')"));
}

// Given the workflow, when read, then every action is pinned to a full commit id.
#[test]
fn every_action_is_pinned_to_full_commit() {
    let uses: Vec<&str> = WORKFLOW
        .lines()
        .filter_map(|line| line.split_once("uses: ").map(|(_, action)| action))
        .collect();
    assert_ne!(uses.len(), 0);
    for action in uses {
        let sha = action
            .split_whitespace()
            .next()
            .and_then(|word| word.split_once('@'))
            .map(|(_, sha)| sha)
            .unwrap_or_default();
        assert_eq!(sha.len(), 40, "not pinned: {action}");
        assert!(sha.bytes().all(|byte| byte.is_ascii_hexdigit()));
    }
}
