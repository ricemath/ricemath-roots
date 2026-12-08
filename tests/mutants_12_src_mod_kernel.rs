//! Kernel selection of the `simd` feature, seen through [`batch_kernel`]. The choice is cached
//! once per process, so each environment setting is checked in its own child process.
#![cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]

use ricemath_roots::batch::batch_kernel;
use std::process::Command;

const SETTING: &str = "RICEMATH_ROOTS_BATCH_KERNEL";
const EXPECTED: &str = "MUTANTS_12_EXPECTED_KERNEL";
const CHILD: &str = "child_reports_the_expected_kernel";

#[test]
fn child_reports_the_expected_kernel() {
    // Does nothing unless a parent test below asks for a check.
    if let Ok(expected) = std::env::var(EXPECTED) {
        assert_eq!(batch_kernel(), expected);
    }
}

fn check_in_child(setting: Option<&str>, expected: &str) {
    let mut command = Command::new(std::env::current_exe().unwrap());
    command.args(["--exact", CHILD]).env(EXPECTED, expected);
    match setting {
        Some(value) => command.env(SETTING, value),
        None => command.env_remove(SETTING),
    };
    let output = command.output().unwrap();
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{setting:?}: {text}");
    assert!(text.contains("1 passed"), "the child did not run: {text}");
}

/// The kernel of this CPU when nothing forces the scalar one.
fn cpu_kernel() -> &'static str {
    if std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma") {
        "x86-64-v3 avx2"
    } else {
        "scalar"
    }
}

#[test]
fn the_scalar_setting_forces_the_scalar_kernel() {
    check_in_child(Some("scalar"), "scalar");
}

#[test]
fn without_the_scalar_setting_the_cpu_decides() {
    check_in_child(None, cpu_kernel());
    // Only the exact word "scalar" forces the scalar kernel.
    check_in_child(Some("SCALAR"), cpu_kernel());
    check_in_child(Some(""), cpu_kernel());
}

#[test]
fn one_of_avx2_and_fma_alone_selects_the_scalar_kernel() {
    // QEMU gives a CPU with only one of the two features; without QEMU there is nothing to check.
    for cpu in ["Haswell,-fma", "Haswell,-avx2"] {
        let output = Command::new("qemu-x86_64")
            .args(["-cpu", cpu])
            .arg(std::env::current_exe().unwrap())
            .args(["--exact", CHILD])
            .env(EXPECTED, "scalar")
            .env_remove(SETTING)
            .output();
        match output {
            Ok(output) => assert!(output.status.success(), "{cpu}: {output:?}"),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return,
            Err(error) => panic!("{cpu}: {error}"),
        }
    }
}
