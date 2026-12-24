//! Fixed CPU archive release contracts; no YAML dependency is needed.
const WORKFLOW: &str = include_str!("../.github/workflows/c-release.yml");
const GUIDE: &str = include_str!("../docs/c-api.md");

#[test]
fn fixed_cpu_archives_have_explicit_levels_and_no_native() {
    // Given the release matrix, when read, then both x86 platforms have all levels.
    assert!(!WORKFLOW.contains("target-cpu=native"));
    for target in ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"] {
        for level in ["baseline", "x86-64-v3", "x86-64-v4"] {
            assert!(WORKFLOW.contains(&format!("target: {target}\n            level: {level}")));
        }
    }
    assert!(WORKFLOW.contains("target-cpu=${{ matrix.level }}"));
    assert!(WORKFLOW.contains("${TARGET}-${LEVEL}"));
    assert!(WORKFLOW.contains("c-archive-${{ matrix.target }}-${{ matrix.level }}"));
}

#[test]
fn windows_arm64_archive_is_in_matrix_and_guide() {
    // Given the release matrix and guide, when read, then Windows on Arm64 has a baseline archive.
    assert!(WORKFLOW.contains(
        "target: aarch64-pc-windows-msvc\n            level: baseline\n            os: windows-11-arm"
    ));
    assert!(WORKFLOW.contains("-arch=$arch -host_arch=$arch"));
    assert!(WORKFLOW.contains("Microsoft.VisualStudio.Component.VC.Tools.ARM64"));
    assert!(WORKFLOW.contains("test \"${#archives[@]}\" -eq 10"));
    assert!(GUIDE.contains("ricemath-roots-capi-<version>-aarch64-pc-windows-msvc.zip"));
}

#[test]
fn archive_replay_precedes_upload_and_reports_unrun_v4() {
    // Given staged libraries, when replay runs, then baseline bits are checked before upload.
    let replay = WORKFLOW.find("name: Replay the staged libraries");
    let upload = WORKFLOW.find("uses: actions/upload-artifact@");
    assert!(replay.is_some() && replay < upload);
    for required in [
        "tests/c-archives/replay.c",
        "cmp",
        "built and not run",
        "--notes-file",
        "-C target-feature=-fma",
    ] {
        assert!(WORKFLOW.contains(required), "missing {required}");
    }
}

#[test]
fn normal_archive_is_first_and_cpu_requirements_are_explained() {
    // Given the C guide, when read, then baseline is first and processor limits are explicit.
    let baseline = GUIDE.find("normal archive is recommended");
    let v3 = GUIDE.find("x86-64-v3");
    assert!(baseline.is_some() && baseline < v3);
    for required in [
        "AVX2",
        "AVX-512",
        "illegal instruction",
        "lscpu",
        "Coreinfo",
        "built and not run",
    ] {
        assert!(GUIDE.contains(required), "missing {required}");
    }
}
