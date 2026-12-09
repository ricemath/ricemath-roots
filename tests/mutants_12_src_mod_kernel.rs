//! The kernel selection of the `simd` feature, with and without the scalar override.
//! The selection is cached for the life of a process, so each case runs in a child process.
#![cfg(all(feature = "simd", feature = "std"))]

use std::process::Command;

use ricemath_roots::batch::batch_kernel;

const OVERRIDE: &str = "RICEMATH_ROOTS_BATCH_KERNEL";
const EXPECTED: &str = "MUTANTS_12_EXPECTED_KERNEL";

fn hardware_kernel() -> &'static str {
    #[cfg(target_arch = "x86_64")]
    if std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma") {
        return "x86-64-v3 avx2";
    }
    if cfg!(all(target_arch = "aarch64", target_feature = "neon")) {
        return "aarch64 neon";
    }
    "scalar"
}

// Given the override variable unset, set to "scalar" or set to another word, when a fresh process
// asks for the kernel, then only the exact word "scalar" turns the vector kernel off.
#[test]
fn only_the_scalar_override_turns_the_vector_kernel_off() {
    if let Ok(expected) = std::env::var(EXPECTED) {
        assert_eq!(batch_kernel(), expected);
        return;
    }
    let cases = [
        (None, hardware_kernel()),
        (Some("scalar"), "scalar"),
        (Some("vector"), hardware_kernel()),
    ];
    for (value, expected) in cases {
        let mut child = Command::new(std::env::current_exe().unwrap());
        child
            .args([
                "--exact",
                "only_the_scalar_override_turns_the_vector_kernel_off",
            ])
            .env(EXPECTED, expected)
            .env_remove(OVERRIDE);
        if let Some(value) = value {
            child.env(OVERRIDE, value);
        }
        let output = child.output().unwrap();
        let text = String::from_utf8_lossy(&output.stdout);
        assert!(output.status.success(), "{value:?}: {text}");
        assert!(text.contains("1 passed"), "{value:?}: {text}");
    }
}
