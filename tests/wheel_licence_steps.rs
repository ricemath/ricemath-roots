//! Offline contract: every wheel build stages the licence files, and every wheel job checks them.

const WHEELS: &str = include_str!("../.github/workflows/wheels.yml");
const STAGE: &str = "bash tools/python/stage_licences.sh";
const CHECK: &str = "python3 -I tools/python/check_wheel_licences.py wheelhouse";

/// Split the workflow into (job name, job text) pairs. A job starts at a line with two spaces,
/// then a name, then a colon.
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line == "jobs:" {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        let is_job_header = line.len() > 2
            && line.starts_with("  ")
            && !line.starts_with("   ")
            && line.ends_with(':');
        if is_job_header {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        }
        if let Some((_, body)) = out.last_mut() {
            body.push_str(line);
            body.push('\n');
        }
    }
    out
}

/// Split a job into its steps. A step starts at a line with six spaces, then a dash.
fn steps(job: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in job.lines() {
        if line.starts_with("      - ") {
            out.push(String::new());
        }
        if let Some(step) = out.last_mut() {
            step.push_str(line);
            step.push('\n');
        }
    }
    out
}

/// Return one message per step that runs `maturin build` without the stage call in the same step.
fn steps_missing_stage(text: &str) -> Vec<String> {
    let mut errors = Vec::new();
    for (name, job) in jobs(text) {
        for step in steps(&job) {
            if step.contains("maturin build") && !step.contains(STAGE) {
                errors.push(format!(
                    "job {name}: a maturin build step does not stage the licence files"
                ));
            }
        }
    }
    errors
}

/// Return one message per wheel job that builds wheels without a check before its upload.
fn jobs_missing_check(text: &str) -> Vec<String> {
    let mut errors = Vec::new();
    for (name, job) in jobs(text) {
        if !job.contains("maturin build") {
            continue;
        }
        let upload = job.find("upload-artifact");
        let check = job.find(CHECK);
        match (check, upload) {
            (Some(c), Some(u)) if c < u => {}
            _ => errors.push(format!("job {name}: no licence check before the upload")),
        }
    }
    errors
}

// Given the wheels workflow, when read, then every step that runs maturin build stages the licence files.
#[test]
fn every_maturin_build_step_stages_the_licences() {
    assert_eq!(steps_missing_stage(WHEELS), Vec::<String>::new());
    let wheel_jobs = jobs(WHEELS)
        .into_iter()
        .filter(|(_, j)| j.contains("maturin build"))
        .count();
    assert_eq!(
        wheel_jobs, 2,
        "the wheels and freethreaded jobs build wheels"
    );
}

// Given the wheels workflow, when read, then the source package job does not stage the licences.
#[test]
fn sdist_job_does_not_stage_the_licences() {
    let (_, sdist) = jobs(WHEELS)
        .into_iter()
        .find(|(n, _)| n == "sdist")
        .expect("sdist job exists");
    assert!(!sdist.contains("stage_licences.sh"));
}

// Given the wheels workflow, when read, then each wheel job checks its wheels before the upload.
#[test]
fn every_wheel_job_checks_its_wheels_before_upload() {
    assert_eq!(jobs_missing_check(WHEELS), Vec::<String>::new());
}

// Given a copy of the workflow with the stage call removed, when read, then the test refuses it.
#[test]
fn a_changed_copy_without_the_stage_call_is_refused() {
    let changed = WHEELS.replacen(&format!("{STAGE}\n"), "", 1);
    assert_ne!(changed, WHEELS);
    assert_ne!(steps_missing_stage(&changed), Vec::<String>::new());
}

// Given a copy of the workflow with the check moved after the upload, when read, then it is refused.
#[test]
fn a_changed_copy_with_the_check_after_upload_is_refused() {
    let changed = WHEELS.replacen(
        &format!("        run: {CHECK}\n"),
        "        run: echo skipped\n",
        1,
    );
    assert_ne!(changed, WHEELS);
    assert_ne!(jobs_missing_check(&changed), Vec::<String>::new());
}

// Given the wheels workflow, when read, then the source package is the artifact wheels-sdist and publish needs the sdist job.
#[test]
fn publish_takes_the_source_package_with_the_wheels() {
    let all = jobs(WHEELS);
    let sdist = &all
        .iter()
        .find(|(n, _)| n == "sdist")
        .expect("sdist job exists")
        .1;
    assert!(sdist.contains("name: wheels-sdist"));
    assert!(!sdist.contains("extra-sdist"));
    let publish = &all
        .iter()
        .find(|(n, _)| n == "publish")
        .expect("publish job exists")
        .1;
    assert!(publish.contains("needs: [wheels, sdist]"));
    assert!(publish.contains("pattern: wheels-*"));
}

// Given the build and check scripts, when read, then the source package is vendored, fixed in time, and checked offline.
#[test]
fn source_package_scripts_vendor_and_check_offline() {
    let build = include_str!("../tools/python/build_sdist.sh");
    assert!(build.contains("cargo vendor --locked"));
    assert!(build.contains("mtime = 0") || build.contains("mtime=0"));
    let check = include_str!("../tools/python/sdist_install_check.sh");
    assert!(check.contains("CARGO_NET_OFFLINE=true"));
    assert!(
        check.contains("pip install --no-index --no-deps --no-build-isolation")
            || check.contains("--no-index --no-deps --no-build-isolation")
    );
}
