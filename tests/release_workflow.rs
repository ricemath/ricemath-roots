//! Offline contract checks for the crates.io release workflow (organisation token form).

const WORKFLOW: &str = include_str!("../.github/workflows/release.yml");
const TOKEN: &str = "CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}";
const FOUND: &str = "if: steps.exists.outputs.found == 'false'";

// This checks the fixed layout of the file without a YAML dependency.
fn valid(workflow: &str) -> bool {
    let Some((head, rest)) = workflow.split_once("\n  publish-crate:\n") else {
        return false;
    };
    let triggers = head
        .split_once("\non:\n")
        .and_then(|(_, tail)| tail.split("\npermissions:").next())
        .unwrap_or_default();
    let uses: Vec<_> = workflow
        .lines()
        .filter_map(|line| line.split_once("uses:"))
        .collect();
    let pinned = !uses.is_empty()
        && uses.iter().all(|(_, action)| {
            action
                .split_whitespace()
                .next()
                .and_then(|word| word.split_once('@'))
                .is_some_and(|(_, sha)| {
                    sha.len() == 40 && sha.bytes().all(|byte| byte.is_ascii_hexdigit())
                })
        });
    let steps: Vec<&str> = rest.split("\n      - ").collect();
    let publish: Vec<_> = steps
        .iter()
        .filter(|step| step.starts_with("run: cargo publish --locked"))
        .collect();
    let step_ok = publish.len() == 1
        && publish.iter().all(|step| {
            step.contains(&format!("\n        {FOUND}\n"))
                && step.contains(&format!("\n        env:\n          {TOKEN}"))
                && step.matches("secrets.").count() == 1
        });
    triggers.contains("tags: [\"v*\"]")
        && !triggers.contains("workflow_dispatch")
        && head.contains("\npermissions:\n  contents: read\n")
        && rest.starts_with("    needs: check\n")
        && rest.contains("\n    environment: crates-io\n")
        && rest.contains("\n      contents: read\n")
        && rest.contains("id: exists")
        && !workflow.contains("id-token")
        && !workflow.contains("crates-io-auth-action")
        && workflow.matches("secrets.").count() == 1
        && workflow.matches(TOKEN).count() == 1
        && pinned
        && step_ok
}

// Given the workflow, when read, then it uses only the organisation token in the publish step.
#[test]
fn release_workflow_uses_org_token() {
    assert!(valid(WORKFLOW));
    assert!(!WORKFLOW.contains("id-token"));
    assert!(!WORKFLOW.contains("crates-io-auth-action"));
    assert_eq!(WORKFLOW.matches("secrets.").count(), 1);
}

// Given a copy with the token at job level or in a second step, when checked, then it fails.
#[test]
fn rejects_token_at_job_level_or_second_step() {
    assert!(valid(WORKFLOW));
    let job_level = WORKFLOW.replace(
        "    environment: crates-io\n",
        &format!("    environment: crates-io\n    env:\n      {TOKEN}\n"),
    );
    assert!(!valid(&job_level));
    let second_step = format!(
        "{WORKFLOW}      - run: echo again\n        env:\n          {TOKEN}\n"
    );
    assert!(!valid(&second_step));
    let oidc = WORKFLOW.replace(
        "      contents: read\n    steps:",
        "      contents: read\n      id-token: write\n    steps:",
    );
    assert!(!valid(&oidc));
    let unguarded = WORKFLOW.replace(FOUND, "if: always()");
    assert!(!valid(&unguarded));
}
