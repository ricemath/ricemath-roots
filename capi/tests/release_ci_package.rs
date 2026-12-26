//! Offline contract checks: each job of release-ci.yml tests the unpacked crate package.
use core::error::Error;
use std::{fs, path::Path};

fn read(path: &str) -> Result<String, Box<dyn Error>> {
    Ok(fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(path),
    )?)
}

/// The text of one job: from its name line to the next job name line.
fn job<'a>(workflow: &'a str, name: &str) -> Result<&'a str, Box<dyn Error>> {
    let (_, tail) = workflow
        .split_once(&format!("\n  {name}:\n"))
        .ok_or("job missing")?;
    Ok(tail.split("\n\n  ").next().unwrap_or(tail))
}

// Given release-ci.yml, when each of the jobs native, musl and emulated is read, then it packages
// the core crate, unpacks the .crate file and tests it from the unpacked folder.
#[test]
fn every_job_tests_the_unpacked_package() -> Result<(), Box<dyn Error>> {
    let workflow = read(".github/workflows/release-ci.yml")?;
    for name in ["native", "musl", "emulated"] {
        let text = job(&workflow, name)?;
        assert!(
            text.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}"
        );
        assert!(text.contains("tar -xzf"), "{name}");
        assert!(
            text.contains("\"$LIB_CRATE\"-*"),
            "{name}: crate name from LIB_CRATE"
        );
    }
    assert!(job(&workflow, "native")?.contains("cargo test --release)"));
    assert!(job(&workflow, "musl")?.contains("cargo test --release)"));
    assert!(job(&workflow, "emulated")?.contains("cross test --release --target"));
    Ok(())
}

// Given the native and the Alpine job, when they find the package, then they need exactly one
// .crate file; given the Windows runner, then the path goes through cygpath.
#[test]
fn native_and_alpine_check_one_crate_file_and_windows_uses_cygpath() -> Result<(), Box<dyn Error>> {
    let workflow = read(".github/workflows/release-ci.yml")?;
    for name in ["native", "musl"] {
        assert!(
            job(&workflow, name)?.contains("expected exactly one .crate file"),
            "{name}"
        );
    }
    let native = job(&workflow, "native")?;
    assert!(native.contains("[ \"$RUNNER_OS\" = Windows ]"));
    assert!(native.contains("cygpath -u"));
    assert!(native.contains("CARGO_TARGET_DIR=\"$GITHUB_WORKSPACE/target/package-test\""));
    Ok(())
}

// Given the emulated job, when it runs cross, then CROSS_CONFIG names .github/cross.toml, which has
// one table for each target and a native runner for s390x and powerpc64le.
#[test]
fn emulated_job_has_a_cross_config_for_each_target() -> Result<(), Box<dyn Error>> {
    let workflow = read(".github/workflows/release-ci.yml")?;
    let emulated = job(&workflow, "emulated")?;
    assert!(emulated.contains("CROSS_CONFIG: ${{ github.workspace }}/.github/cross.toml"));
    let config = read(".github/cross.toml")?;
    for target in [
        "i686-unknown-linux-gnu",
        "armv7-unknown-linux-gnueabihf",
        "s390x-unknown-linux-gnu",
        "riscv64gc-unknown-linux-gnu",
        "powerpc64le-unknown-linux-gnu",
    ] {
        assert!(emulated.contains(&format!("- {target}")), "{target}");
        let table = format!("[target.{target}]");
        let (_, tail) = config.split_once(&table).ok_or("table missing")?;
        let body = tail.split('[').next().unwrap_or_default();
        let native = body.contains("runner = \"native\"");
        assert_eq!(
            native,
            target.starts_with("s390x") || target.starts_with("powerpc64le")
        );
    }
    Ok(())
}
