//! Kernel name checks for the dispatch in `src/simd/mod.rs`.
//! Without the `simd` feature the module is not compiled, so the name is always "scalar".
//! With `simd` and `std`, the name is one of the three known names, and it is "scalar" when the
//! override variable says so. The selection is cached per process, so the override case runs in a
//! child process.
use ricemath_roots::batch::batch_kernel;

#[cfg(not(feature = "simd"))]
#[test]
fn without_the_simd_feature_the_kernel_is_scalar() {
    // Given a build without `simd`, when the kernel name is read, then it is exactly "scalar".
    assert_eq!(batch_kernel(), "scalar");
}

#[cfg(all(feature = "simd", feature = "std"))]
#[test]
fn the_kernel_name_is_a_known_name_and_the_override_gives_scalar() {
    use std::process::Command;
    const OVERRIDE: &str = "RICEMATH_ROOTS_BATCH_KERNEL";
    const CHILD: &str = "MUTANTS_14_CHILD";
    let name = batch_kernel();
    if std::env::var(CHILD).is_ok() {
        // Child: the override is "scalar", so the name is "scalar" on every machine.
        assert_eq!(name, "scalar");
        return;
    }
    // Given any machine, when the kernel name is read, then it is one of the three names.
    assert!(["scalar", "x86-64-v3 avx2", "aarch64 neon"].contains(&name));
    // Given the override "scalar", when a fresh process reads the name, then it is "scalar".
    let output = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "the_kernel_name_is_a_known_name_and_the_override_gives_scalar",
        ])
        .env(CHILD, "1")
        .env(OVERRIDE, "scalar")
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success() && text.contains("1 passed"),
        "{text}"
    );
}
