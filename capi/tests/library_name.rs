//! Linux only: the built shared library names itself by SONAME, not by its build folder.
#![cfg(target_os = "linux")]
use core::error::Error;
use std::{path::PathBuf, process::Command};

fn library() -> Result<PathBuf, Box<dyn Error>> {
    // The cdylib of `cargo build` (the default debug profile) in the target folder.
    let target = match std::env::var_os("CARGO_TARGET_DIR") {
        Some(dir) => PathBuf::from(dir),
        None => PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("target"),
    };
    let path = target.join("debug").join("libricemath_roots_capi.so");
    if !path.is_file() {
        // The cdylib is not built by `cargo test` alone: build it with the same cargo, offline.
        let status = Command::new(env!("CARGO"))
            .args(["build", "--offline", "-p", "ricemath-roots-capi"])
            .status()?;
        if !status.success() {
            return Err("cargo build of ricemath-roots-capi failed".into());
        }
    }
    if !path.is_file() {
        return Err(format!("missing {}", path.display()).into());
    }
    Ok(path)
}

fn run(program: &str, args: &[&str]) -> Result<String, Box<dyn Error>> {
    let output = Command::new(program).args(args).output()?;
    if !output.status.success() {
        return Err(format!(
            "{program} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    Ok(String::from_utf8(output.stdout)?)
}

// Given the built library, when readelf reads its dynamic section, then the SONAME is
// libricemath_roots_capi.so.
#[test]
fn linux_library_has_soname() -> Result<(), Box<dyn Error>> {
    let path = library()?;
    let text = run("readelf", &["-d", path.to_str().ok_or("path")?])?;
    assert!(
        text.contains("Library soname: [libricemath_roots_capi.so]"),
        "{text}"
    );
    Ok(())
}

// Given a program linked with the full path of the library, when readelf lists its NEEDED
// entries, then the entry is the short name libricemath_roots_capi.so, not the path.
#[test]
fn program_linked_by_full_path_needs_short_name() -> Result<(), Box<dyn Error>> {
    let path = library()?;
    let dir = std::env::temp_dir().join(format!("rm-soname-{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    let source = dir.join("main.c");
    std::fs::write(&source, "int main(void) { return 0; }\n")?;
    let program = dir.join("main");
    let full = path.to_str().ok_or("path")?;
    // --no-as-needed keeps the entry even though the program uses no symbol of the library.
    let args = [
        source.to_str().ok_or("path")?,
        "-Wl,--no-as-needed",
        full,
        "-o",
        program.to_str().ok_or("path")?,
    ];
    run("cc", &args)?;
    let text = run("readelf", &["-d", program.to_str().ok_or("path")?])?;
    std::fs::remove_dir_all(&dir)?;
    let needed: Vec<&str> = text
        .lines()
        .filter(|line| line.contains("(NEEDED)"))
        .collect();
    assert!(
        needed
            .iter()
            .any(|line| line.contains("[libricemath_roots_capi.so]")),
        "{text}"
    );
    assert!(!needed.iter().any(|line| line.contains('/')), "{text}");
    Ok(())
}
