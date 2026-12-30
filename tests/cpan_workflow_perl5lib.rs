//! Checks the CPAN workflow: every job that calls cpanm must export PERL5LIB.
// Checks that every job of the CPAN workflow that calls cpanm also writes PERL5LIB to GITHUB_ENV.
// cpanm installs into ~/perl5 for a non-root user, so later steps need PERL5LIB to find the modules.
use std::fs;

// The crate package does not carry `.github/`: in an unpacked package there is no workflow to read,
// so the check returns without asserting. tools/gate.sh runs it on the repository.
#[test]
fn every_cpanm_job_exports_perl5lib() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/.github/workflows/cpan.yml");
    if !std::path::Path::new(path).exists() {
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
