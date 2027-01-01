//! Runs the "Verify tag matches tarball version" step of the CPAN workflow with bash.
//! The step must accept the tags v0.2.0 and perl-v0.2.0 for the tarball of v0.2.0, and reject v0.2.1.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const STEP_NAME: &str = "      - name: Verify tag matches tarball version";

// Returns the `run:` text of the named step, with its 10-space indent removed.
fn step_run_text(workflow: &str) -> String {
    let mut lines = workflow.lines();
    let found = lines.by_ref().any(|l| l == STEP_NAME);
    assert!(found, "step not found in cpan.yml");
    let mut body = String::new();
    let mut in_run = false;
    for line in lines {
        if !in_run {
            if line == "        run: |" {
                in_run = true;
            }
            continue;
        }
        if line.starts_with("      - ") || (!line.is_empty() && !line.starts_with("          ")) {
            break;
        }
        body.push_str(line.strip_prefix("          ").unwrap_or(""));
        body.push('\n');
    }
    assert!(in_run, "no run: block in the verify step");
    body
}

fn bash_available() -> bool {
    Command::new("bash")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success())
}

// Runs the step in an empty folder that holds the tarball of v0.2.0; returns true when it passes.
fn step_passes(script: &str, tag: &str, case: &str) -> bool {
    let dir: PathBuf =
        std::env::temp_dir().join(format!("cpan-tag-check-{}-{}", std::process::id(), case));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("dist")).expect("create dist");
    fs::write(dir.join("dist/Math-RiceMath-Roots-v0.2.0.tar.gz"), b"").expect("write tarball");
    let env_file = dir.join("github_env");
    fs::write(&env_file, b"").expect("write env file");
    let script_path = dir.join("step.sh");
    fs::write(&script_path, script).expect("write script");
    let status = Command::new("bash")
        .arg(Path::new(&script_path))
        .current_dir(&dir)
        .env("TAG", tag)
        .env("GITHUB_ENV", &env_file)
        .status()
        .expect("run bash");
    if status.success() {
        let written = fs::read_to_string(&env_file).expect("read env file");
        assert!(
            written.contains("VERSION=v0.2.0"),
            "VERSION not written: {written}"
        );
    }
    let _ = fs::remove_dir_all(&dir);
    status.success()
}

#[test]
fn verify_step_accepts_matching_tags_and_rejects_other_version() {
    if !Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(".github")
        .exists()
    {
        eprintln!("skipping workflow checks: .github is absent from this package");
        return;
    }
    if !bash_available() {
        assert!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
            "bash is missing and RICEMATH_REPO_TESTS=1"
        );
        println!("SKIP: bash is missing; the CPAN tag check was not run");
        return;
    }
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/.github/workflows/cpan.yml");
    let workflow = fs::read_to_string(path).expect("read cpan.yml");
    let script = step_run_text(&workflow);
    assert!(
        step_passes(&script, "v0.2.0", "v020"),
        "tag v0.2.0 must pass"
    );
    assert!(
        step_passes(&script, "perl-v0.2.0", "perl-v020"),
        "tag perl-v0.2.0 must pass"
    );
    assert!(
        !step_passes(&script, "v0.2.1", "v021"),
        "tag v0.2.1 must fail"
    );
}
