#![cfg(unix)]
//! Tests of tools/lint.sh in a temporary git repository with two language folders and false linters.
//! The folder tools/ is absent in the unpacked crate file: each test then prints one line and passes.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn script() -> Option<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        println!("tools/ is not here (unpacked crate file): lint script test skipped");
        return None;
    }
    let text = fs::read_to_string(root.join("tools/lint.sh")).expect("tools/lint.sh is missing");
    Some(text)
}

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("lint-script-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn tool(bin: &Path, name: &str, status: i32) {
    let path = bin.join(name);
    fs::write(
        &path,
        format!("#!/bin/sh\necho \"{name} finding\" >&2\nexit {status}\n"),
    )
    .unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
}

fn git(repo: &Path, args: &[&str]) {
    let ok = Command::new("git")
        .current_dir(repo)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(args)
        .status()
        .unwrap()
        .success();
    assert!(ok, "git {args:?} failed");
}

/// A repository with tools/lint.sh, perl/ and matlab/, committed, with a shared branch at the head.
fn repo(name: &str, text: &str) -> PathBuf {
    let dir = temp(name);
    fs::create_dir_all(dir.join("tools")).unwrap();
    fs::create_dir_all(dir.join("perl/lib")).unwrap();
    fs::create_dir_all(dir.join("matlab")).unwrap();
    fs::write(dir.join("tools/lint.sh"), text).unwrap();
    fs::write(dir.join("perl/lib/A.pm"), "package A;\n1;\n").unwrap();
    fs::write(dir.join("matlab/a.m"), "x = 1;\n").unwrap();
    git(&dir, &["init", "-q"]);
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-q", "-m", "first"]);
    git(&dir, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    dir
}

fn run(dir: &Path, bin: &Path, args: &[&str]) -> Output {
    let path = format!("{}:/usr/bin:/bin", bin.display());
    Command::new("sh")
        .current_dir(dir)
        .env_clear()
        .env("PATH", path)
        .env("HOME", dir.join("home"))
        .args(["tools/lint.sh"])
        .args(args)
        .output()
        .unwrap()
}

fn text(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

fn good_bin(name: &str) -> PathBuf {
    let bin = temp(name);
    for t in ["perlcritic", "podchecker", "mh_lint", "mh_style"] {
        tool(&bin, t, 0);
    }
    bin
}

#[test]
fn clean_branch_names_no_language() {
    let Some(lint) = script() else { return };
    let dir = repo("clean", &lint);
    let out = run(&dir, &good_bin("clean-bin"), &[]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(!text(&out).contains("lint:"), "{}", text(&out));
}

#[test]
fn new_file_lints_only_its_language() {
    let Some(lint) = script() else { return };
    let dir = repo("new", &lint);
    fs::write(dir.join("matlab/new.m"), "y = 2;\n").unwrap();
    let out = run(&dir, &good_bin("new-bin"), &[]);
    let t = text(&out);
    assert!(out.status.success(), "{t}");
    assert!(t.contains("lint: matlab is done"), "{t}");
    assert!(!t.contains("perl"), "{t}");
}

#[test]
fn finding_exits_1_and_names_language() {
    let Some(lint) = script() else { return };
    let dir = repo("finding", &lint);
    let bin = good_bin("finding-bin");
    tool(&bin, "mh_lint", 1);
    let out = run(&dir, &bin, &["matlab"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(
        text(&out).contains("lint: matlab has findings"),
        "{}",
        text(&out)
    );
}

#[test]
fn missing_tool_fails() {
    let Some(lint) = script() else { return };
    let dir = repo("missing", &lint);
    let bin = temp("missing-bin");
    let out = run(&dir, &bin, &["matlab"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(
        text(&out).contains("lint: matlab has findings"),
        "{}",
        text(&out)
    );
}
