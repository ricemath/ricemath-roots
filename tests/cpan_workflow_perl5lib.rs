//! Checks the CPAN workflow: every job that calls cpanm must export PERL5LIB.
// Checks that every job of the CPAN workflow that calls cpanm also writes PERL5LIB to GITHUB_ENV.
// cpanm installs into ~/perl5 for a non-root user, so later steps need PERL5LIB to find the modules.
use std::fs;

// The crate package does not carry `.github/`: in an unpacked package there is no workflow to read,
// so the check returns without asserting. tools/gate.sh runs it on the repository.
#[test]
fn every_cpanm_job_exports_perl5lib() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/.github/workflows/cpan.yml");
    if !std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(".github")
        .exists()
    {
        eprintln!("skipping workflow checks: .github is absent from this package");
        return;
    }
    let text = fs::read_to_string(path).expect("read cpan.yml");
    let mut jobs: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line == "jobs:" {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        if line.len() > 2
            && line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
        {
            jobs.push((line.trim().to_string(), String::new()));
        } else if let Some(last) = jobs.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    assert!(!jobs.is_empty(), "no jobs found in cpan.yml");
    let mut checked = 0;
    for (name, body) in &jobs {
        if body.contains("cpanm ") {
            checked += 1;
            assert!(
                body.contains("cpanminus")
                    && body.contains("GITHUB_ENV")
                    && body.contains("PERL5LIB="),
                "job {name} calls cpanm but does not install cpanminus and write PERL5LIB to GITHUB_ENV"
            );
        }
    }
    assert!(checked > 0, "no job calls cpanm");
}

const SETUP_JAVA: &str = "actions/setup-java@b6effb05e454b25005698d916606bdc6ffcbf961";

// These parsers cover the fixed, space-indented layout of the repository workflows.
fn sections(text: &str, prefix: &str) -> Vec<String> {
    let mut result: Vec<String> = Vec::new();
    for line in text.lines() {
        if line.starts_with(prefix)
            && !line[prefix.len()..].starts_with(' ')
            && (prefix != "  " || line.ends_with(':') && !line.trim_start().starts_with('#'))
        {
            result.push(String::new());
        }
        if let Some(section) = result.last_mut() {
            section.push_str(line);
            section.push('\n');
        }
    }
    result
}

fn lib_names(text: &str) -> Vec<String> {
    let mut result = Vec::new();
    for (index, _) in text.match_indices("LIB_") {
        let name: String = text[index..]
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        if !result.contains(&name) {
            result.push(name);
        }
    }
    result
}

fn prerequisites(text: &str) -> Vec<String> {
    let mut errors = Vec::new();
    let (header, jobs) = text.split_once("\njobs:\n").expect("workflow has jobs");
    for job in sections(jobs, "  ") {
        let (job_env, _) = job.split_once("    steps:").expect("job has steps");
        let mut earlier = format!("{header}\n{job_env}");
        for step in sections(&job, "      - ") {
            let exported = earlier
                .lines()
                .filter(|line| line.contains("GITHUB_ENV"))
                .collect::<Vec<_>>()
                .join("\n");
            let available = format!("{header}\n{job_env}\n{exported}\n{step}");
            for name in lib_names(&step) {
                let defined = available.lines().any(|line| {
                    line.trim_start().starts_with(&format!("{name}:"))
                        || line.trim_start().starts_with(&format!("{name}="))
                        || line.contains(&format!("echo \"{name}="))
                });
                if !defined {
                    errors.push(format!("undefined ${name}"));
                }
            }
            if step.lines().any(|line| {
                line.trim_start().starts_with("cpanm ")
                    || line.trim_start().starts_with("run: cpanm ")
                    || line.trim_start().starts_with("- run: cpanm ")
            }) && !(earlier.contains("install -y cpanminus")
                && earlier.contains("PERL5LIB=")
                && earlier.contains("GITHUB_ENV"))
            {
                errors.push(
                    "cpanm needs an earlier cpanminus install and PERL5LIB in GITHUB_ENV".into(),
                );
            }
            if (step.contains("-m pytest ") || step.contains("pytest -"))
                && !earlier
                    .lines()
                    .any(|line| line.contains("pip install") && line.contains("pytest"))
            {
                errors.push("pytest needs an earlier pip install".into());
            }
            if ["/javac\"", "/java\"", "mvn ", "javac ", "java --"]
                .iter()
                .any(|call| step.contains(call))
                && !(earlier.contains(SETUP_JAVA)
                    && earlier.contains("distribution: temurin")
                    && earlier.contains("java-version: '25'"))
            {
                errors.push("Java needs an earlier pinned setup-java for Temurin 25".into());
            }
            earlier.push_str(&step);
        }
    }
    errors
}

// Given release workflows, when checked, then variables and tool installs precede their use.
#[test]
fn release_jobs_define_variables_and_install_tools_before_use() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join(".github").exists() {
        eprintln!("skipping workflow checks: .github is absent from this package");
        return;
    }
    for name in [
        "maven",
        "release",
        "npm",
        "wheels",
        "nuget",
        "cpan",
        "c-release",
        "release-ci",
    ] {
        let text = fs::read_to_string(root.join(format!(".github/workflows/{name}.yml")))
            .expect("workflow in the present .github folder must be readable");
        let errors = prerequisites(&text);
        assert!(errors.is_empty(), "{name}.yml: {errors:#?}");
        if name == "maven" {
            assert!(
                !text.contains("JAVA_HOME_"),
                "use setup-java's JAVA_HOME only"
            );
            let replay = text.split_once("\n  replay:\n").expect("replay job").1;
            let build = replay
                .find("--features catalog --target-dir target/java/catalog")
                .expect("build callback helper");
            let stage = replay
                .find("tools/java/stage_jar_replay.py")
                .expect("stage replay source");
            let call = replay.find("\"$JAVA_HOME/bin/java\"").expect("run replay");
            assert!(build < stage && stage < call);
            assert!(replay.contains("-Dricemath.roots.catalog="));
            assert!(replay.contains("catalog_helper-${{ matrix.helper }}"));
        }
        if name == "nuget" {
            let package = text.split_once("\n  package:\n").expect("package job").1;
            assert!(
                package.find("uses: dtolnay/rust-toolchain@")
                    < package.find("run: bash csharp/pack.sh")
            );
            assert!(package.contains("run: cargo fetch --locked"));
        }
    }
}

// Given an undefined variable, when checked, then its name appears in the diagnostic.
#[test]
fn undefined_lib_name_is_reported() {
    for name in ["$LIB_MISSING", "${LIB_MISSING}", "${{ env.LIB_MISSING }}"] {
        let text = format!("jobs:\n  test:\n    steps:\n      - run: echo {name}\n");
        let errors = prerequisites(&format!("\n{text}"));
        assert_eq!(errors, ["undefined $LIB_MISSING"]);
    }
}

// Given late installs or an install in another job, when checked, then tool calls fail.
#[test]
fn late_or_cross_job_installs_are_rejected() {
    for (call, install) in [
        (
            "cpanm FFI::Platypus",
            "sudo apt-get install -y cpanminus\n          echo PERL5LIB=x >> $GITHUB_ENV"
                .to_string(),
        ),
        (
            "python -m pytest -q",
            "python -m pip install pytest".to_string(),
        ),
        (
            "mvn package",
            format!(
                "uses: {SETUP_JAVA}\n        with:\n          distribution: temurin\n          java-version: '25'"
            ),
        ),
    ] {
        let text =
            format!("\njobs:\n  test:\n    steps:\n      - run: {call}\n      - run: {install}\n");
        assert!(
            !prerequisites(&text).is_empty(),
            "late install accepted: {call}"
        );
        let text = format!(
            "\njobs:\n  install:\n    steps:\n      - run: {install}\n  test:\n    steps:\n      - run: {call}\n"
        );
        assert!(
            !prerequisites(&text).is_empty(),
            "cross-job install accepted: {call}"
        );
    }
}

// Given the Java replay source, when staged, then only its catalog lookup uses the helper.
#[test]
fn java_replay_staging_keeps_the_production_solver_lookup() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").exists() {
        eprintln!("skipping replay staging: tools is absent from this package");
        return;
    }
    let out = std::env::temp_dir().join(format!("roots-jar-replay-{}", std::process::id()));
    let status = std::process::Command::new("python3")
        .arg("-I")
        .arg(root.join("tools/java/stage_jar_replay.py"))
        .arg(out.join("ReplayTest.java"))
        .status()
        .expect("stage replay");
    assert!(status.success());
    let source = fs::read_to_string(out.join("ReplayTest.java")).expect("read staged replay");
    assert!(source.contains("System.getProperty(\"ricemath.roots.catalog\")"));
    assert!(!source.contains("Roots.nativeFunction(\"catalog_fd2\""));
    assert!(source.contains("lookup.find(\"rm_roots_catalog_fd2\")"));
    assert!(source.contains("Roots.class.getMethod(method"));
    fs::remove_dir_all(out).expect("remove temporary replay");
}

// Given step-local variables and missing Perl exports, when checked, then neither leaks into later steps.
#[test]
fn local_variables_and_missing_perl_exports_are_rejected() {
    let workflow = "\njobs:\n  test:\n    steps:\n      - run: echo setup\n        env:\n          LIB_LOCAL: value\n      - run: echo $LIB_LOCAL\n";
    assert_eq!(prerequisites(workflow), ["undefined $LIB_LOCAL"]);
    for install in [
        "sudo apt-get install -y cpanminus",
        "echo PERL5LIB=x >> $GITHUB_ENV",
    ] {
        let workflow = format!(
            "\njobs:\n  test:\n    steps:\n      - run: {install}\n      - run: cpanm FFI::Platypus\n"
        );
        assert_ne!(prerequisites(&workflow), Vec::<String>::new());
    }
}
