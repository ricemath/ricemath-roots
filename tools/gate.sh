#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"
# Discover installed user tools before both prerequisite probes and the full gate.
# Keep caller-provided tools ahead of these fallback installation prefixes.
for d in "$HOME/.local/go/bin" "$HOME/go/bin" "$HOME/perl5/bin" \
         "$HOME/.local/share/miss_hit/bin" \
         "$HOME/.local/lib/node_modules/typescript/bin" \
         "$HOME/.local/share/ricemath-js-tools/node_modules/.bin" \
         "$HOME"/.local/share/alire/toolchains/*/bin \
         "$HOME/.alire/bin" "$HOME/.local/ada/bin" \
         "$HOME/.local/opt/gnatcheck/gate-bin" "$HOME/.local/rlang/bin"; do
  [ ! -d "$d" ] || PATH="$PATH:$d"
done
cd "$(dirname "$0")/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

# These entry points exercise the same prerequisite checks used by the full gate.
fail() { printf 'ERROR: %s\n' "$*" >&2; exit 1; }
have() { command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"; }
require_tools() {
  local tool missing=0
  for tool in "$@"; do
    if ! command -v "$tool" >/dev/null 2>&1; then
      printf 'ERROR: required tool %s is not installed\n' "$tool" >&2
      missing=1
    fi
  done
  [ "$missing" -eq 0 ] || fail "install the missing tools and put them on PATH before running the gate"
}
require_target() {
  have rustup
  local installed
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  grep -qx "$1" <<< "$installed" || fail "required Rust target $1 is not installed"
}
# crates.io package: the file list of `cargo package --list` holds only allowed paths and the
# required files, and a gzip tar archive of the listed files stays far below the 10 MB limit.
check_package() {
  local list
  list=$(cargo package --list --allow-dirty --offline --config 'patch.crates-io.ricemath-core.path="vendor/generated/num-core"') \
    || fail "crates.io package: cargo package --list failed"
  python3 -I - "$list" <<'PY'
import os
import sys
import tarfile
import tempfile

ALLOWED = {"Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
           "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md",
           "CITATION.cff"}
ALLOWED_DIRS = ("src/", "tests/", "examples/", "benches/")
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5_000_000


def die(message):
    print(f"ERROR: crates.io package: {message}", file=sys.stderr)
    sys.exit(1)


paths = [line.strip() for line in sys.argv[1].splitlines() if line.strip()]
for path in paths:
    if path not in ALLOWED and not path.startswith(ALLOWED_DIRS):
        die(f"path not allowed in the package: {path}")
for path in REQUIRED:
    if path not in paths:
        die(f"required file missing from the package: {path}")
fd, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(fd)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if os.path.isfile(path):
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    die(f"archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(paths)} files, archive {size} bytes")
PY
  python3 -I tools/check_package_files.py "$list" \
    || fail "crates.io package: a bench, test or example of Cargo.toml is not in the package"
  python3 -I tools/check_package_files.py --self-test "$list" \
    || fail "crates.io package: self-test of tools/check_package_files.py failed"
}
if [ "${1:-}" = --check-package ]; then
  check_package
  exit 0
fi
if [ "${1:-}" = --check-tool ]; then
  have "${2:?tool required}"
  exit 0
fi
if [ "${1:-}" = --check-tools ]; then
  shift
  require_tools "$@"
  exit 0
fi
if [ "${1:-}" = --check-target ]; then
  require_target "${2:?target required}"
  exit 0
fi
if [ "${1:-}" = --self-test ]; then
  have node
  node - "$PWD/tools/gate.sh" <<'JS'
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const {spawnSync} = require('node:child_process');
const gate = process.argv[2];
const temp = fs.mkdtempSync(path.join(os.tmpdir(), 'roots-gate-test-'));
try {
  // Given only the host target, When the gate checks a cross target, Then it
  // fails clearly without reporting a skipped check.
  fs.writeFileSync(path.join(temp, 'rustup'),
    '#!/bin/bash\nprintf "%s\\n" x86_64-unknown-linux-gnu\n', {mode: 0o755});
  const env = {...process.env, HOME: temp, PATH: `${temp}:${process.env.PATH}`};
  for (const target of ['thumbv7em-none-eabihf', 'aarch64-unknown-linux-gnu',
                        'wasm32-unknown-unknown']) {
    const result = spawnSync('/bin/bash', [gate, '--check-target', target],
      {env, encoding: 'utf8', timeout: 10000});
    assert.equal(result.error, undefined);
    assert.notEqual(result.status, 0, `missing ${target} must fail`);
    assert.ok(result.stderr.includes(target), result.stderr);
    assert.ok(!`${result.stdout}${result.stderr}`.includes('SKIPPED'));
  }
  // Given an installed target, When checked, Then the check passes.
  const installed = spawnSync('/bin/bash', [gate, '--check-target',
    'x86_64-unknown-linux-gnu'], {env, encoding: 'utf8', timeout: 10000});
  assert.equal(installed.status, 0, installed.stderr);
  // Given a missing cross target, When the full gate runs, Then it stops
  // before compilation and never reports success or a skipped step.
  fs.writeFileSync(path.join(temp, 'node'), '#!/bin/bash\nexit 0\n', {mode: 0o755});
  const full = spawnSync('/bin/bash', [gate],
    {env, encoding: 'utf8', timeout: 10000});
  assert.equal(full.error, undefined);
  assert.notEqual(full.status, 0);
  assert.ok(full.stderr.includes('required Rust target thumbv7em-none-eabihf'));
  assert.ok(!`${full.stdout}${full.stderr}`.includes('SKIPPED'));
  assert.ok(!full.stdout.includes('GATE GREEN'));
  // Given a missing tool, When checked, Then it fails with the tool's name.
  const missing = spawnSync('/bin/bash', [gate, '--check-tool',
    'roots-gate-nonexistent-tool'], {env, encoding: 'utf8', timeout: 10000});
  assert.equal(missing.error, undefined);
  assert.notEqual(missing.status, 0);
  assert.ok(missing.stderr.includes('required tool roots-gate-nonexistent-tool'));
  assert.ok(!`${missing.stdout}${missing.stderr}`.includes('SKIPPED'));
  // Given multiple missing tools, When preflight runs, Then it reports every
  // missing tool in one failure so provisioning can address them together.
  const multiple = spawnSync('/bin/bash', [gate, '--check-tools', 'bash',
    'roots-gate-missing-first', 'roots-gate-missing-second'],
    {env, encoding: 'utf8', timeout: 10000});
  assert.equal(multiple.error, undefined);
  assert.notEqual(multiple.status, 0);
  for (const tool of ['roots-gate-missing-first', 'roots-gate-missing-second']) {
    assert.ok(multiple.stderr.includes(`required tool ${tool} is not installed`));
  }
  assert.ok(!multiple.stderr.includes('required tool bash'));
  assert.ok(!`${multiple.stdout}${multiple.stderr}`.includes('SKIPPED'));
  // Given missing required tools, When the full gate runs, Then it fails
  // before compilation and reports all missing tools without claiming success.
  fs.writeFileSync(path.join(temp, 'rustup'),
    '#!/bin/bash\nprintf "%s\\n" thumbv7em-none-eabihf aarch64-unknown-linux-gnu wasm32-unknown-unknown\n');
  for (const tool of ['dirname', 'grep']) {
    fs.symlinkSync(`/usr/bin/${tool}`, path.join(temp, tool));
  }
  const missingBash = spawnSync('/bin/bash', [gate],
    {env: {...env, PATH: temp}, encoding: 'utf8', timeout: 10000});
  assert.equal(missingBash.error, undefined);
  assert.notEqual(missingBash.status, 0);
  assert.ok(missingBash.stderr.includes('required tool bash is not installed'),
    missingBash.stderr);
  assert.ok(!`${missingBash.stdout}${missingBash.stderr}`.includes('SKIPPED'));
  fs.symlinkSync('/bin/bash', path.join(temp, 'bash'));
  const fullMissingTools = spawnSync('/bin/bash', [gate],
    {env: {...env, PATH: temp}, encoding: 'utf8', timeout: 10000});
  assert.equal(fullMissingTools.error, undefined);
  assert.notEqual(fullMissingTools.status, 0);
  for (const tool of ['tsc', 'gnatformat', 'gnatcheck', 'mh_style',
                      'gnatprove', 'perlcritic', 'perltidy', 'blood']) {
    assert.ok(fullMissingTools.stderr.includes(`required tool ${tool} is not installed`),
      fullMissingTools.stderr);
  }
  assert.ok(!`${fullMissingTools.stdout}${fullMissingTools.stderr}`.includes('SKIPPED'));
  assert.ok(!fullMissingTools.stdout.includes('GATE GREEN'));
  // Given no Node executable, When the full gate starts, Then bootstrap fails clearly.
  fs.renameSync(path.join(temp, 'node'), path.join(temp, 'saved-node'));
  const missingNode = spawnSync('/bin/bash', [gate],
    {env: {...env, PATH: temp}, encoding: 'utf8', timeout: 10000});
  assert.equal(missingNode.error, undefined);
  assert.notEqual(missingNode.status, 0);
  assert.ok(missingNode.stderr.includes('required tool node is not installed'),
    missingNode.stderr);
  assert.ok(!`${missingNode.stdout}${missingNode.stderr}`.includes('SKIPPED'));
  fs.renameSync(path.join(temp, 'saved-node'), path.join(temp, 'node'));
  // Given installed tools, When preflight runs, Then it succeeds silently.
  const tools = spawnSync('/bin/bash', [gate, '--check-tools', 'bash', 'node'],
    {env, encoding: 'utf8', timeout: 10000});
  assert.equal(tools.error, undefined);
  assert.equal(tools.status, 0, tools.stderr);
  assert.equal(tools.stdout + tools.stderr, '');
  // Given a tool in a supported user prefix, When checked through the public
  // entry point, Then discovery matches the full gate's tool discovery.
  for (const [prefix, tool] of [
    ['.local/ada/bin', 'roots-gate-ada-tool'],
    ['.local/share/miss_hit/bin', 'roots-gate-matlab-tool'],
    ['.local/lib/node_modules/typescript/bin', 'roots-gate-typescript-tool'],
  ]) {
    const bin = path.join(temp, prefix);
    fs.mkdirSync(bin, {recursive: true});
    fs.writeFileSync(path.join(bin, tool), '#!/bin/bash\nexit 0\n', {mode: 0o755});
    const discovered = spawnSync('/bin/bash', [gate, '--check-tool', tool],
      {env, encoding: 'utf8', timeout: 10000});
    assert.equal(discovered.error, undefined);
    assert.equal(discovered.status, 0, discovered.stderr);
  }
  // Given a failed rustup, When targets are queried, Then the query error fails.
  fs.writeFileSync(path.join(temp, 'rustup'), '#!/bin/bash\nexit 7\n');
  const broken = spawnSync('/bin/bash', [gate, '--check-target',
    'thumbv7em-none-eabihf'], {env, encoding: 'utf8', timeout: 10000});
  assert.equal(broken.error, undefined);
  assert.notEqual(broken.status, 0);
  assert.ok(broken.stderr.includes('cannot list installed Rust targets'));
  // crates.io package step: a stub cargo prints a file list. The list of this
  // repository comes from the real cargo, so no file list is typed here.
  const real = spawnSync('cargo', ['package', '--list', '--allow-dirty', '--offline'],
    {cwd: path.dirname(path.dirname(gate)), encoding: 'utf8', timeout: 50000});
  assert.equal(real.status, 0, real.stderr);
  const repoList = real.stdout.split('\n').filter((line) => line.trim() !== '');
  const listFile = path.join(temp, 'package-list');
  const stubDir = path.join(temp, 'stub-cargo');
  fs.mkdirSync(stubDir);
  fs.writeFileSync(path.join(stubDir, 'cargo'),
    `#!/bin/bash\ncat ${JSON.stringify(listFile)}\n`, {mode: 0o755});
  const packageEnv = {...env, PATH: `${stubDir}:${process.env.PATH}`};
  const checkPackage = (lines) => {
    fs.writeFileSync(listFile, lines.join('\n') + '\n');
    const result = spawnSync('/bin/bash', [gate, '--check-package'],
      {env: packageEnv, encoding: 'utf8', timeout: 20000});
    assert.equal(result.error, undefined);
    return result;
  };
  // Given the list of this repository, When checked, Then it passes and
  // prints the file count and the archive size.
  const good = checkPackage(repoList);
  assert.equal(good.status, 0, good.stderr);
  assert.match(good.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
  // Given an extra path, When checked, Then it fails and names the path.
  const extra = checkPackage([...repoList, 'tools/gate.sh']);
  assert.notEqual(extra.status, 0);
  assert.ok(extra.stderr.includes('tools/gate.sh'), extra.stderr);
  // Given a list without LICENSE-MIT, When checked, Then it fails.
  const noLicence = checkPackage(repoList.filter((line) => line !== 'LICENSE-MIT'));
  assert.notEqual(noLicence.status, 0);
  assert.ok(noLicence.stderr.includes('LICENSE-MIT'), noLicence.stderr);
  // Given a cargo that exits 1, When checked, Then the step fails.
  fs.writeFileSync(path.join(stubDir, 'cargo'), '#!/bin/bash\nexit 1\n');
  const failing = checkPackage(repoList);
  assert.notEqual(failing.status, 0);
  assert.ok(failing.stderr.includes('cargo package --list failed'), failing.stderr);
  console.log('gate prerequisite tests passed');
} finally {
  fs.rmSync(temp, {recursive: true, force: true});
}
JS
  exit 0
fi

require_tools bash node
step "gate prerequisite regression tests"
bash tools/gate.sh --self-test

step "required Rust targets"
for target in thumbv7em-none-eabihf aarch64-unknown-linux-gnu wasm32-unknown-unknown; do
  require_target "$target"
done

step "required tools"
require_tools bash nice grep find sort cmp awk diff cp mkdir dirname python3 cargo rustup gcc g++ cc c++ clang-tidy cppcheck node tsc ruff \
            mh_style mh_lint mh_metric mkoctfile octave go gofumpt goimports \
            staticcheck golangci-lint aarch64-linux-gnu-gcc gprbuild gnat \
            gnatformat gnatcheck gnatprove maturin perl podchecker perlcritic \
            perltidy prove gfortran fpm R Rscript javac java javadoc kotlinc dotnet swift blood

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write

step "crates.io package: file list and size"
check_package

step "crate package: tests run from the unpacked package (no python3, node or git)"
# A user who downloads the crate and runs `cargo test` must see green tests. The package is unpacked
# in a new temporary folder outside the repository and tested there with a PATH of only cargo, rustc,
# cc, gcc, ld, as and ar, plus stubs of python3, node and git that end with 127. Only python3 and bash
# builtins make the files: the gate may run with a thin PATH. ricemath-core 0.1.3 is not on
# crates.io yet: cargo is called with --config patch.crates-io.ricemath-core.path (proved way).
python3 -I - "$PWD" <<'PY'
import os
import re
import shutil
import stat
import subprocess
import sys
import tarfile
import tempfile
from pathlib import Path

repo = Path(sys.argv[1]).resolve()
PATCH = 'patch.crates-io.ricemath-core.path="vendor/generated/num-core"'


def die(message):
    print(f"ERROR: package test: {message}", file=sys.stderr)
    sys.exit(1)


def run(args, cwd, env=None):
    return subprocess.run(args, cwd=cwd, env=env, text=True, stdout=subprocess.PIPE,
                          stderr=subprocess.STDOUT, check=False)


def unpack(tmp):
    """Return the folder of the unpacked package of ricemath-roots."""
    for old in (repo / "target" / "package").glob("ricemath-roots-*.crate"):
        old.unlink()
    made = run(["cargo", "package", "--no-verify", "--allow-dirty", "--offline", "--config", PATCH], repo)
    src = tmp / "unpacked"
    src.mkdir()
    if made.returncode != 0:
        die("cargo package failed:\n" + made.stdout)
    crates = sorted((repo / "target" / "package").glob("ricemath-roots-*.crate"))
    if len(crates) != 1:
        die(f"expected exactly one .crate file, found {len(crates)}")
    with tarfile.open(crates[0]) as tar:
        tar.extractall(src, filter="data")
    folders = [p for p in src.iterdir() if p.is_dir()]
    if len(folders) != 1:
        die("the .crate file must hold one folder")
    # This copy is only for this test: cargo does not use [patch.crates-io] of a package manifest.
    shutil.copytree(repo / "vendor/generated/num-core", folders[0] / "vendor/generated/num-core")
    return folders[0]


def thin_path(tmp):
    """A folder with links to the build tools and stubs for python3, node and git."""
    bindir = tmp / "bin"
    bindir.mkdir()
    for name in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
        found = shutil.which(name)
        if found is None and name in ("cargo", "rustc", "cc"):
            die(f"{name} not found")
        if found is not None:
            os.symlink(found, bindir / name)
    for name in ("python3", "node", "git"):
        stub = bindir / name
        stub.write_text(f"#!/bin/sh\necho '{name} is not available in the package test' >&2\nexit 127\n")
        stub.chmod(stub.stat().st_mode | stat.S_IXUSR)
    return bindir


tmp = Path(tempfile.mkdtemp(prefix="ricemath-package-test-"))
try:
    folder = unpack(tmp)
    env = dict(os.environ)
    env["PATH"] = str(thin_path(tmp))
    env["CARGO_TARGET_DIR"] = str(repo / "target" / "package-test")
    # Each run unpacks into a new folder, and env!("CARGO_MANIFEST_DIR") in the test binaries holds
    # that folder. Drop the cached builds of the package so no binary points to an old folder.
    # The whole build folder goes, not only the fingerprints: a test binary built from an older unpack
    # (a build script output or a deps binary) keeps the old CARGO_MANIFEST_DIR and reads a missing file.
    shutil.rmtree(repo / "target" / "package-test", ignore_errors=True)
    result = run(["cargo", "test", "--offline", "-j", "2", "--config", PATCH], folder, env)
    if result.returncode != 0:
        print(result.stdout)
        die("cargo test failed in the unpacked package")
    counts = re.findall(r"^test result: ok\. (\d+) passed", result.stdout, flags=re.M)
    total = sum(int(n) for n in counts)
    print(f"package tests: {'+'.join(counts)} = {total} passed")
    if total == 0:
        die("no test ran in the unpacked package")
finally:
    shutil.rmtree(tmp, ignore_errors=True)
PY

step "third-party notices: NOTICE carries the licence texts of the compiled crates"
python3 -I tools/third_party_notices.py --check || fail "NOTICE is old; run python3 -I tools/third_party_notices.py --write"

step "wheels workflow: py-v* publish job, pins, id-token scope (standard-library check)"
python3 -I - <<'PY'
# Plain text parse of .github/workflows/wheels.yml (standard library). Checks: tag trigger py-v*
# only, workflow_dispatch, job publish (needs wheels, py-v tags only, environment pypi with its
# URL, version and file-name checks, pypa/gh-action-pypi-publish), id-token: write only in
# publish, and every uses: line pinned to a 40-hex commit with a version comment.
import re
import sys
from pathlib import Path

URL = "https://pypi.org/p/pyrmathroots"
PUBLISH_CHECKS = [
    (r"^    needs:\s*\[\s*wheels\s*,\s*sdist\s*\]\s*$", "publish must need the build job wheels and the job sdist"),
    (r"^    runs-on:\s*ubuntu-24\.04\s*$", "publish must run on ubuntu-24.04"),
    (r"^      name:\s*pypi\s*$", "publish environment must be pypi"),
    (r"^      id-token: write\s*$", "publish must have id-token: write"),
    (r"^\s*packages-dir:\s*dist\s*$", "pypi publish must set packages-dir: dist"),
    (r"uses:\s*pypa/gh-action-pypi-publish@[0-9a-f]{40}\b", "publish must use pypa/gh-action-pypi-publish"),
]
PUBLISH_LITERALS = [
    ("startsWith(github.ref, 'refs/tags/py-v')", "publish must run only on refs/tags/py-v"),
    (f"url: {URL}", f"publish environment url must be {URL}"),
    ("pyproject.toml", "publish must check python/pyproject.toml against the tag"),
    ("GITHUB_REF_NAME#py-v", "publish must compare the version with the tag"),
    ("pyrmathroots-*", "publish must check that dist files start with pyrmathroots-"),
    ("pattern: wheels-*", "publish must download the wheels-* artifacts"),
    ("merge-multiple: true", "publish must merge the wheels-* artifacts"),
]


def check(text):
    """Return every fault of the workflow text; an empty list means it passes."""
    errors = []
    tags = []
    for group in re.findall(r"tags:\s*\[([^\]]*)\]", text):
        tags += [v.strip().strip("\"'") for v in group.split(",") if v.strip()]
    if tags != ["py-v*"]:
        errors.append(f"tag trigger must be exactly py-v*, found {tags}")
    if not re.search(r"^  workflow_dispatch:", text, re.MULTILINE):
        errors.append("workflow_dispatch trigger is missing")
    lines = text.splitlines()
    start = next((i for i, line in enumerate(lines) if line == "  publish:"), None)
    publish = None
    if start is None:
        errors.append("job publish is missing")
    else:
        end = next((j for j in range(start + 1, len(lines)) if re.match(r"^  \S", lines[j])), len(lines))
        publish = "\n".join(lines[start:end])
        errors += [m for p, m in PUBLISH_CHECKS if not re.search(p, publish, re.MULTILINE)]
        errors += [m for lit, m in PUBLISH_LITERALS if lit not in publish]
    if len(re.findall(r"id-token:\s*write", text)) != 1 or publish is None or "id-token: write" not in publish:
        errors.append("id-token: write must appear only in the publish job")
    for lineno, line in enumerate(lines, 1):
        match = re.search(r"uses:\s*(\S+)", line)
        if not match:
            continue
        pin = re.search(r"@([^\s#]+)", match.group(1))
        if not pin or not re.fullmatch(r"[0-9a-f]{40}", pin.group(1)):
            errors.append(f"line {lineno}: uses: {match.group(1)} is not pinned to a 40-hex commit")
        if not re.search(r"#\s*\S", line):
            errors.append(f"line {lineno}: uses: line has no version comment")
    # The in-image script must pin rustup to stable before maturin runs cargo metadata, so that the
    # components of rust-toolchain.toml (clippy, rustfmt) are not synced again inside the image.
    export = "export RUSTUP_TOOLCHAIN=stable"
    build = "-m maturin build --release --locked --out ../wheelhouse"
    if export not in text or text.find(export) > text.find(build):
        errors.append("wheel-in-image.sh must export RUSTUP_TOOLCHAIN=stable before maturin build")
    return errors


def main(argv):
    """Check the workflow, or self-test broken copies of it."""
    good = Path(".github/workflows/wheels.yml").read_text(encoding="utf-8")
    if argv[1:] == ["--self-test"]:
        if check(good):
            sys.exit(f"ERROR: self-test: the real workflow fails: {check(good)}")
        cases = {
            "without the publish job": good.split("\n  publish:")[0] + "\n",
            "unpinned action": good.replace(
                "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1", "actions/checkout@v7", 1),
            "v* tag trigger": good.replace('tags: ["py-v*"]', 'tags: ["v*"]', 1),
            "id-token in a build job": good.replace(
                "      contents: read\n    steps:\n      - uses: actions/checkout",
                "      contents: read\n      id-token: write\n    steps:\n      - uses: actions/checkout", 1),
            "wrong environment url": good.replace(URL, "https://example.invalid/p/x", 1),
            "no RUSTUP_TOOLCHAIN export": good.replace("export RUSTUP_TOOLCHAIN=stable\n", "", 1),
        }
        for label, text in cases.items():
            if not check(text):
                sys.exit(f"ERROR: self-test: {label} passed the check")
        print(f"wheels workflow check self-test: {len(cases)} broken copies rejected")
        return
    errors = check(good)
    for error in errors:
        print(f"ERROR: wheels workflow: {error}", file=sys.stderr)
    if errors:
        sys.exit(1)
    print("wheels workflow: py-v* trigger, publish job, pins and id-token scope OK")


main(sys.argv)
PY

step "npm workflow: tag-only publish, dry run on manual runs, environment npm, pins (standard-library check)"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml
# npm keywords: the packed-package test needs every Cargo keyword in wasm/js/package.json (offline check).
step "npm keywords: every Cargo keyword is listed in wasm/js/package.json"
cargo test --offline --locked -j 2 --test npm_keywords
# npm packed package: the same test as npm.yml step "Test the packed package" (pack, install, test).
step "npm packed package: node --test wasm/tests/package.mjs"
node --test wasm/tests/package.mjs
step "GitHub Actions pins: known-bad pin absent, every uses: pinned to 40 hex (standard-library check)"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py
step "Rust toolchain input: dtolnay/rust-toolchain commit pins name their toolchain (standard-library check)"
python3 -I tools/check_toolchain_input.py --self-test
python3 -I tools/check_toolchain_input.py

step "User text: no plan row, no task name, no task before a row name (standard-library check)"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py

step "Python package version equals the crate version (standard-library check)"
python3 -I - <<'PY'
# `version` of python/pyproject.toml must equal `version` of the root Cargo.toml.
# Self-test first: the check must reject two texts with different versions.
import sys
import tomllib
from pathlib import Path


def fault(cargo, pyproject):
    """Return the fault of the two file texts, or None when the versions are equal."""
    crate = tomllib.loads(cargo)["package"]["version"]
    python = tomllib.loads(pyproject)["project"]["version"]
    if crate != python:
        return f"python/pyproject.toml has version {python}, Cargo.toml has {crate}"
    return None


def main():
    """Self-test the comparison, then check the two files of the repository."""
    crate = '[package]\nversion = "1.2.3"\n'
    differs = fault(crate, '[project]\nversion = "1.2.4"\n')
    if not differs or fault(crate, '[project]\nversion = "1.2.3"\n'):
        sys.exit("ERROR: self-test: version check does not work")
    error = fault(
        Path("Cargo.toml").read_text(encoding="utf-8"),
        Path("python/pyproject.toml").read_text(encoding="utf-8"),
    )
    if error:
        sys.exit(f"ERROR: {error}")
    print("Python package version equals the crate version")


main()
PY

step "workflow runners: no retired macOS runner in .github/workflows (standard-library check)"
python3 -I - <<'PY'
# Retired GitHub runner labels fail: a job on them never gets a runner or stops at once.
# Self-test first: the check must reject a workflow line naming a retired runner.
import re
import sys
from pathlib import Path

RETIRED = re.compile(r"macos-1[34]\b")


def faults(text):
    return [n for n, line in enumerate(text.splitlines(), 1) if RETIRED.search(line)]


def main(argv):
    broken = "jobs:\n  b:\n    runs-on: macos-1" + "3\n"
    if not faults(broken) or faults("runs-on: macos-15\n"):
        sys.exit("ERROR: self-test: runner check does not work")
    bad = []
    for path in sorted(Path(".github/workflows").glob("*.yml")):
        for n in faults(path.read_text(encoding="utf-8")):
            bad.append(f"{path}:{n}")
    for entry in bad:
        print(f"ERROR: retired macOS runner in {entry}", file=sys.stderr)
    if bad:
        sys.exit(1)
    print("workflow runners: no retired macOS runner")


main(sys.argv)
PY
step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public solver has a spec, each spec names a solver module (standard-library check)"
python3 -I tools/check_specs.py

step "Rust minimum supported version"
MSRV=$(sed -n 's/^rust-version = "\([^"]*\)"$/\1/p' Cargo.toml)
if [ -z "$MSRV" ]; then fail "Cargo.toml does not declare rust-version"; fi
if rustup toolchain list | grep -qx "$MSRV" || rustup toolchain list | grep -qx "$MSRV-x86_64-unknown-linux-gnu"; then
  RUSTUP_TOOLCHAIN="$MSRV" CARGO_TARGET_DIR=target/msrv cargo check --offline --locked --release --workspace --lib
elif [ "${CI:-false}" = true ]; then
  fail "Rust $MSRV toolchain is required in CI"
else
  printf 'SKIPPED: Rust %s toolchain is not installed\n' "$MSRV"
fi

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort)
if [ -z "$C_FILES" ]; then fail "no C files"
elif have gcc; then
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES; fi
fi
step "JavaScript lint v1"
# Some repositories have no js/ directory; absent optional search roots are harmless.
for f in $(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true); do have node && node --check "$f"; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null)" ] && have tsc; then tsc -p tools/lint/tsconfig.lint.json; fi
step "source register: every public function has its sources and method, or a gap line (standard-library check)"
python3 -I tools/bibliography.py --check
step "every public function documents Usage, Examples, See also (and Errors) (standard-library check)"
python3 -I tools/lint/check_fn_docs.py
step "Python: package name prefix is pyrmath"
# The two parts of each prefix are written apart so this file does not name the old prefix.
a='py''rm'; b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then fail "old Python name prefix: rename to pyrmath"; fi
step "Python lint v1"
if have ruff; then ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort); fi
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report matches committed output"
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp docs/validation-report.json target/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
if require_target thumbv7em-none-eabihf; then
  cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf
else
  fail "rust target thumbv7em-none-eabihf is not installed on this host"
fi

step "SIMD feature: clippy and tests with --features simd"
cargo clippy --offline --locked $J -p ricemath-roots --all-targets --features simd -- -D warnings
cargo test --offline --locked $J -p ricemath-roots --features simd
cargo build --offline --locked $J -p ricemath-roots --no-default-features --features simd

step "SIMD: batch tests with the scalar kernel forced"
RICEMATH_ROOTS_BATCH_KERNEL=scalar cargo test --offline --locked $J -p ricemath-roots --features simd --test batch --test batch_kernels

step "SIMD: aarch64 NEON kernels pass clippy and build without std (aarch64-unknown-linux-gnu)"
if require_target aarch64-unknown-linux-gnu; then
  cargo clippy --offline --locked $J -p ricemath-roots --features simd --target aarch64-unknown-linux-gnu --all-targets -- -D warnings
  cargo build --offline --locked $J -p ricemath-roots --features simd --lib --no-default-features --target aarch64-unknown-linux-gnu
else
  fail "rust target aarch64-unknown-linux-gnu is not installed"
fi

step "SIMD: aarch64 batch tests under qemu-user"
QEMU=$(command -v qemu-aarch64-static || command -v qemu-aarch64 || true)
if ! require_target aarch64-unknown-linux-gnu; then
  fail "rust target aarch64-unknown-linux-gnu is not installed; aarch64 tests under qemu-user"
elif [ -z "$QEMU" ]; then
  fail "qemu-aarch64 is not installed; aarch64 tests under qemu-user"
elif ! have aarch64-linux-gnu-gcc >/dev/null; then
  fail "aarch64-linux-gnu-gcc is not installed; aarch64 tests under qemu-user"
elif [ ! -d /usr/aarch64-linux-gnu ]; then
  fail "sysroot /usr/aarch64-linux-gnu is missing; aarch64 tests under qemu-user"
else
  CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="$QEMU -L /usr/aarch64-linux-gnu" cargo test --offline --locked $J -p ricemath-roots --features simd --target aarch64-unknown-linux-gnu --lib --test batch --test batch_kernels
fi

step "C archives: baseline and supported fixed CPU levels have equal replay bits"
bash tests/c-archives/check.sh

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-roots-capi
mkdir -p target/capi

step "C library: C99 smoke test"
if command -v cc >/dev/null 2>&1; then
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_roots_capi.a -ldl -lpthread -lm -o target/capi/smoke
  target/capi/smoke
else
  fail "cc is not installed; C library smoke test"
fi

step "C library: package folder with pkg-config and CMake files works after a move"
PKG_A=target/capi/pkg-a; PKG_B=target/capi/pkg-b/moved
rm -rf "$PKG_A" target/capi/pkg-b target/capi/pkg-cmake
mkdir -p "$PKG_A/include" "$PKG_A/lib"
cp capi/include/ricemath_roots.h "$PKG_A/include/"
cp target/release/libricemath_roots_capi.a target/release/libricemath_roots_capi.so "$PKG_A/lib/"
python3 -I tools/c_package_files.py "$PKG_A" --system linux
test -f "$PKG_A/lib/pkgconfig/ricemath_roots.pc"
test -f "$PKG_A/lib/cmake/ricemath_roots/ricemath_rootsConfig.cmake"
test -f "$PKG_A/lib/cmake/ricemath_roots/ricemath_rootsConfigVersion.cmake"
CAPI_VERSION=$(sed -n 's/^version = "\([^"]*\)"/\1/p' capi/Cargo.toml | head -n 1)
grep -qx "Version: $CAPI_VERSION" "$PKG_A/lib/pkgconfig/ricemath_roots.pc"
grep -q "set(PACKAGE_VERSION \"$CAPI_VERSION\")" "$PKG_A/lib/cmake/ricemath_roots/ricemath_rootsConfigVersion.cmake"
mkdir -p "$(dirname "$PKG_B")"; mv "$PKG_A" "$PKG_B"
if command -v pkg-config >/dev/null 2>&1 && command -v cc >/dev/null 2>&1; then
  PKG_CONFIG_PATH="$PKG_B/lib/pkgconfig" pkg-config --exists "ricemath_roots = $CAPI_VERSION"
  # shellcheck disable=SC2046
  cc -std=c99 -Wall -Wextra -Werror -pedantic capi/tests/smoke.c $(PKG_CONFIG_PATH="$PKG_B/lib/pkgconfig" pkg-config --cflags --libs ricemath_roots) -lm -o target/capi/smoke-pkg
  LD_LIBRARY_PATH="$PKG_B/lib" target/capi/smoke-pkg
else
  echo "pkg-config is absent: checked the text of the .pc file only"
  grep -q '^prefix=${pcfiledir}/../..$' "$PKG_B/lib/pkgconfig/ricemath_roots.pc"
  grep -q '^Libs: -L${libdir} -lricemath_roots_capi$' "$PKG_B/lib/pkgconfig/ricemath_roots.pc"
fi
if command -v cmake >/dev/null 2>&1 && command -v cc >/dev/null 2>&1; then
  mkdir -p target/capi/pkg-cmake
  printf 'cmake_minimum_required(VERSION 3.16)\nproject(t C)\nfind_package(ricemath_roots %s REQUIRED)\nadd_executable(smoke_shared ${SRC})\ntarget_link_libraries(smoke_shared ricemath::roots m)\nadd_executable(smoke_static ${SRC})\ntarget_link_libraries(smoke_static ricemath::roots_static)\n' "$CAPI_VERSION" > target/capi/pkg-cmake/CMakeLists.txt
  cmake -S target/capi/pkg-cmake -B target/capi/pkg-cmake/build -DSRC="$PWD/capi/tests/smoke.c" -Dricemath_roots_DIR="$PWD/$PKG_B/lib/cmake/ricemath_roots" > /dev/null
  cmake --build target/capi/pkg-cmake/build > /dev/null
  LD_LIBRARY_PATH="$PKG_B/lib" target/capi/pkg-cmake/build/smoke_shared
  target/capi/pkg-cmake/build/smoke_static
else
  echo "cmake is absent: checked the text of the CMake files only"
  grep -q 'ricemath::roots_static' "$PKG_B/lib/cmake/ricemath_roots/ricemath_rootsConfig.cmake"
  grep -q 'CMAKE_CURRENT_LIST_DIR' "$PKG_B/lib/cmake/ricemath_roots/ricemath_rootsConfig.cmake"
fi

step "C library: header is valid C++11"
if command -v c++ >/dev/null 2>&1; then
  printf '#include "ricemath_roots.h"\n' | c++ -std=c++11 -Wall -Wextra -Werror -fsyntax-only -I capi/include -x c++ -
else
  fail "c++ is not installed; C library header check"
fi

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
if command -v cc >/dev/null 2>&1; then
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_roots_capi.a -ldl -lpthread -lm -o target/capi/example
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_roots_capi -lm -o target/capi/example-shared
  awk '
    $0 == "<!-- expected output of capi/examples/example.c -->" { marker = 1; next }
    marker && $0 == "```text" { block = 1; next }
    block && $0 == "```" { exit }
    block { print }
  ' docs/c-api.md > target/capi/example.expected
  test -s target/capi/example.expected
  target/capi/example > target/capi/example.actual
  diff -u target/capi/example.expected target/capi/example.actual
  LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
  diff -u target/capi/example.expected target/capi/example-shared.actual
else
  fail "cc is not installed; C library example"
fi

step "C library: every example block of docs/c-api.md runs and prints the text on the page"; python3 -I tools/check_c_examples.py

step "MATLAB: generated MEX gateway matches the C header";python3 -I tools/matlab/gen_mex.py --check
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
for tool in mh_style mh_lint mh_metric; do
  have "$tool"; if [ "$tool" = mh_metric ]; then "$tool" --ci matlab; else "$tool" matlab; fi
done
python3 -I - <<'PY'
from pathlib import Path
import re
checks = {'mh:ignore_style': r'mh:ignore_style\s+--\s+\S',
          'pragma Justify': r'Justify\([^,]+,\s*"[^"]+",\s*"[^"\s][^"]*"\)'}
for path in Path('matlab').rglob('*.m'):
    for line in path.read_text().splitlines():
        if any(tag in line and not re.search(pattern, line) for tag, pattern in checks.items()):
            raise SystemExit(f'{path}: lint exception requires a reason')
PY
step "MATLAB: MEX gateway C lint"; if have mkoctfile; then
  MATLAB_INC=$(mkoctfile -p OCTINCLUDEDIR); MATLAB_C="matlab/src/mex_core.c matlab/generated/ricemath_roots_mex.c"
  for f in $MATLAB_C; do gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Imatlab/src -isystem "$MATLAB_INC" -c "$f" -o /dev/null; done
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $MATLAB_C -- -std=c99 -Icapi/include -Imatlab/src -isystem "$MATLAB_INC"; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -I "$MATLAB_INC" $MATLAB_C; fi
fi
step "MATLAB: mkoctfile --mex build and Octave tests"; if have octave && have mkoctfile; then
  mkdir -p target/matlab/test target/python
  CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src matlab/src/mex_core.c matlab/generated/ricemath_roots_mex.c target/release/libricemath_roots_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_roots_mex.mex
  cargo build --offline --locked $J --release -p ricemath-roots-capi --features catalog --target-dir target/python
  cargo run --offline --locked $J --quiet -p ricemath-roots-wasm --features catalog --example catalog_results > target/python/catalog_results.tsv
  CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -DRICEMATH_ROOTS_CATALOG -Icapi/include -Imatlab/src matlab/src/mex_core.c matlab/generated/ricemath_roots_mex.c target/python/release/libricemath_roots_capi.a -ldl -lpthread -lm -o target/matlab/test/ricemath_roots_mex.mex
  RICEMATH_ROOTS_CATALOG=target/python/catalog_results.tsv octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab', 'target/matlab/test', 'matlab/tests'); exit(run_tests())"
fi
step "WebAssembly: module builds; wrapper smoke test and types check under Node"
if ! command -v node >/dev/null 2>&1; then
  fail "node is not installed; WebAssembly checks"
elif ! require_target wasm32-unknown-unknown; then
  fail "rust target wasm32-unknown-unknown is not installed; WebAssembly checks"
else
  cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-roots-wasm
  mkdir -p target/wasm
  cp target/wasm32-unknown-unknown/release/ricemath_roots_wasm.wasm target/wasm/ricemath_roots_wasm.wasm
  node tools/wasm-replay/check-types.mjs target/wasm/ricemath_roots_wasm.wasm
  node tools/wasm-replay/smoke.mjs target/wasm/ricemath_roots_wasm.wasm
  node --test wasm/tests/readme.mjs
  RICEMATH_ROOTS_WASM="$PWD/target/wasm/ricemath_roots_wasm.wasm" node --test wasm/tests/system.mjs
  RICEMATH_ROOTS_WASM="$PWD/target/wasm/ricemath_roots_wasm.wasm" node --test wasm/tests/polynomial.mjs
  RICEMATH_ROOTS_WASM="$PWD/target/wasm/ricemath_roots_wasm.wasm" node --test wasm/tests/sturm.mjs
  RICEMATH_ROOTS_WASM="$PWD/target/wasm/ricemath_roots_wasm.wasm" node --test wasm/tests/typescript/consumer.mjs
fi

step "WebAssembly: catalog replay under Node, same bits as the Rust core (f64 and f32)"
if ! command -v node >/dev/null 2>&1; then
  fail "node is not installed; WebAssembly catalog replay"
elif ! require_target wasm32-unknown-unknown; then
  fail "rust target wasm32-unknown-unknown is not installed; WebAssembly catalog replay"
else
  cargo clippy --offline --locked $J -p ricemath-roots-wasm --features catalog --all-targets -- -D warnings
  cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-roots-wasm --features catalog
  cp target/wasm32-unknown-unknown/release/ricemath_roots_wasm.wasm target/wasm/ricemath_roots_wasm_catalog.wasm
  cargo run --offline --locked $J --quiet -p ricemath-roots-wasm --features catalog --example catalog_results > target/wasm/catalog_results.tsv
  node tools/wasm-replay/replay.mjs target/wasm/ricemath_roots_wasm_catalog.wasm < target/wasm/catalog_results.tsv
  bash wasm/build-simd-pilot.sh
  node --test wasm/tests/simd.mjs
  for variant in normal simd128; do
    node tools/wasm-replay/replay.mjs "target/wasm/pilot-$variant-catalog.wasm" < target/wasm/catalog_results.tsv
  done
  node --test wasm/tests/simd-bits.mjs wasm/tests/simd-fixtures.mjs wasm/tests/simd-report.mjs
fi

step "WebAssembly: example of docs/wasm.md, output as in the document"
if ! command -v node >/dev/null 2>&1; then
  fail "node is not installed; WebAssembly example"
elif ! require_target wasm32-unknown-unknown; then
  fail "rust target wasm32-unknown-unknown is not installed; WebAssembly example"
else
  node wasm/js/example.mjs target/wasm/ricemath_roots_wasm.wasm > target/wasm/example.actual
  awk '
    $0 == "<!-- expected output of wasm/js/example.mjs -->" { marker = 1; next }
    marker && $0 == "```text" { block = 1; next }
    block && $0 == "```" { exit }
    block { print }
  ' docs/wasm.md > target/wasm/example.expected
  test -s target/wasm/example.expected
  diff -u target/wasm/example.expected target/wasm/example.actual
fi

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
export RICEMATH_REPO_TESTS=1
have_tool() { have "$1"; }
have_go() { have_tool go "$1"; }

step "Go: build, vet, standard library only (go/)"
if have_go "Go build and vet"; then
  test ! -e go/go.sum
  ! grep -q '^require' go/go.mod || exit 1
  for f in go/testdata/fixtures/*; do
    cmp -s "$f" "tests/fixtures/$(basename "$f")" || { echo "fixture differs: $f and tests/fixtures/$(basename "$f")"; exit 1; }
  done
  (cd go && go build ./... && go vet -tags ricemath_capi ./...)
fi
step "Go: gofumpt -l and goimports -l print nothing"
if have_go "Go format checks"; then
  for tool in gofumpt goimports; do
    have_tool "$tool"
    out=$("$tool" -l go)
    [ -z "$out" ] || { printf '%s -l lists:\n%s\n' "$tool" "$out"; exit 1; }
  done
fi
step "Go: staticcheck and golangci-lint"
if have_go "Go lint checks"; then
  if have_tool staticcheck; then (cd go && staticcheck -tags ricemath_capi ./...); fi
  if have_tool golangci-lint; then (cd go && golangci-lint run --build-tags ricemath_capi ./...); fi
fi
step "Go: tests with the race detector, benchmarks once"
if have_go "Go tests and benchmarks"; then
  cgo=1 race=-race
  have_tool cc "Go race detector and cgo package"
  (cd go && CGO_ENABLED=$cgo go test ${cgo:+-tags ricemath_capi} ${race:+"$race"} -count=1 ./...)
  (cd go && CGO_ENABLED=$cgo go test ${cgo:+-tags ricemath_capi} -run '^$' -bench . -benchtime 1x ./...)
fi
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
if have_go "Go cross builds"; then
  for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
  done
  (cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
fi
step "Go: the module alone (a copy of go/ outside the repository)"
if have_go "Go module alone"; then
  tmp=$(mktemp -d)
  git archive --format=tar HEAD go | tar -xf - -C "$tmp"
  (
    cd "$tmp/go"
    unset RICEMATH_REPO_TESTS
    export CGO_ENABLED=0
    test "$(go list -m)" = ricemath.com/roots
    go build ./...
    go vet ./...
    go test -count=1 ./...
    go mod tidy -diff
  )
  rm -rf "$tmp"
fi

export GPR_PROJECT_PATH="${GPR_PROJECT_PATH:+$GPR_PROJECT_PATH:}$HOME/.local/ada/share/gpr"
ADA_X="-XRICEMATH_ROOTS_BUILD_ROOT=$PWD/target/ada"
have_ada() { have_tool gprbuild "$1" && have_tool gnat "$1"; }
have_aunit() {
  local d
  local -a dirs
  IFS=: read -r -a dirs <<< "$GPR_PROJECT_PATH"
  dirs+=(/usr/share/gpr "$(dirname "$(command -v gprbuild)")/../share/gpr")
  for d in "${dirs[@]}"; do
    [ ! -f "$d/aunit.gpr" ] || return 0
  done
  fail "aunit is not installed; $1"
}
step "Ada: gprbuild, all warnings are errors, style, assertions (ada/)"
if have_ada "Ada build"; then
  gprbuild -P ada/ricemath_roots.gpr "$ADA_X" -p -j2 -q
fi
step "Ada: gnatformat --check"
if have_ada "Ada format check"; then
  if have_tool gnatformat "Ada format check"; then
    gnatformat -P ada/ricemath_roots.gpr "$ADA_X" --check
  fi
fi
step "Ada: gnatcheck with ada/gnatcheck.rules"
if have_ada "Ada lint check"; then
  if have_tool gnatcheck "Ada lint check"; then
    status=0
    out=$(gnatcheck -P ada/ricemath_roots.gpr "$ADA_X" -q -o "$PWD/target/ada/gnatcheck.out" -rules -from="$PWD/ada/gnatcheck.rules" 2>&1) || status=$?
    if [ "$status" -ne 0 ] || [ -n "$out" ]; then
      printf '%s\n' "$out"
      cat target/ada/gnatcheck.out
      exit 1
    fi
  fi
fi
step "Ada: gnatprove --level=2 --mode=silver on SPARK units"
if have_ada "Ada proof"; then
  if have_tool gnatprove "Ada proof"; then
    gnatprove -P ada/ricemath_roots.gpr "$ADA_X" --level=2 --mode=silver -j2 --checks-as-errors=on --warnings=error
  fi
fi
step "Ada: AUnit tests, Float and Long_Float"
if have_ada "Ada tests"; then
  if have_aunit "Ada tests"; then
    gprbuild -P ada/tests/ricemath_roots_tests.gpr "$ADA_X" -p -j2 -q && (cd ada && ../target/ada/tests/test_main)
  fi
fi
step "Ada: the module alone (a copy of ada/ outside the repository)"
if have_ada "Ada module alone"; then
  tmp=$(mktemp -d)
  git archive --format=tar HEAD ada | tar -xf - -C "$tmp"
  (cd "$tmp/ada" && gprbuild -P ricemath_roots.gpr -p -j2 -q)
  rm -rf "$tmp"
fi

step "Ada: thin C binding agreement test (ada/binding/)"
if have_ada "Ada thin C binding test"; then
  if [ ! -f ada/binding/tests/binding_tests.gpr ]; then
    fail "ada/binding/ does not exist yet"
  else
    gprbuild -P ada/binding/tests/binding_tests.gpr "$ADA_X" -p -j2 -q
    (cd ada && ../target/ada/binding/binding_tests)
  fi
fi

step "Fortran: build with all warnings as errors, replay tests/fixtures over the C library (fortran/)"
if have_tool gfortran "Fortran build" && have_tool fpm "Fortran build"; then
  [ -f target/release/libricemath_roots_capi.a ] || cargo build --offline --locked $J --release -p ricemath-roots-capi
  bash fortran/run_tests.sh
fi

step "COBOL: build with GnuCOBOL (cobc 3 or later), run the tests over the C library (cobol/)"
if have_tool cobc "COBOL build"; then
  [ -f target/release/libricemath_roots_capi.a ] || cargo build --offline --locked $J --release -p ricemath-roots-capi
  bash cobol/run_tests.sh
fi

step "Python: ruff check and ruff format --check (python/)"
if have ruff; then
  ruff check --config tools/lint/ruff.toml python
  ruff format --config tools/lint/ruff.toml --check python
fi
step "Python: package tests under pytest (ctypes over the C library)"
if python3 -c 'import pytest' 2>/dev/null; then
  cargo clippy --offline --locked $J -p ricemath-roots-capi --features catalog --all-targets -- -D warnings
  cargo build --offline --locked $J --release -p ricemath-roots-capi --features catalog --target-dir target/python
  cargo run --offline --locked $J --quiet -p ricemath-roots-wasm --features catalog --example catalog_results > target/python/catalog_results.tsv
  PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_ROOTS_LIB="$PWD/target/python/release/libricemath_roots_capi.so" RICEMATH_ROOTS_CATALOG="$PWD/target/python/catalog_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests
else
  fail "pytest is not installed; Python package tests"
fi

step "Python: load-time check and load with the ctypes layer on each Python 3.11 to 3.14 on this box"
python3 -I tests/test_python_load_time.py || fail "Python load-time annotation check failed"
cargo build --offline --locked $J --release -p ricemath-roots-capi --features catalog --target-dir target/python
python3 -I tools/python/load_matrix.py "$PWD/target/python/release/libricemath_roots_capi.so" "$PWD/python" \
  || fail "Python package does not load and solve on every Python 3.11 to 3.14 found"

step "Python: wheel build (maturin, pyo3 module), install and replay"
if ! have maturin >/dev/null; then
  fail "maturin is not installed; wheel step"
else
  ROOT="$PWD"
  rm -rf target/wheels target/wheel-venv target/wheel-run
  mkdir -p target/wheels target/wheel-run
  # python/pyproject.toml builds pyrmathroots._native_pyo3 from python/pyo3 and packs the ctypes layer as fallback.
  (cd python && CARGO_TARGET_DIR="$ROOT/target/pyo3" maturin build --offline --locked --release -j 2 -i python3 -o "$ROOT/target/wheels")
  WHEEL_COUNT=$(find target/wheels -name 'pyrmathroots-0.2.0-cp311-abi3-*.whl' | wc -l)
  test "$WHEEL_COUNT" -eq 1 || fail "expected one pyrmathroots-0.2.0-cp311-abi3-*.whl, found $WHEEL_COUNT"
  WHEEL=$(find target/wheels -name 'pyrmathroots-0.2.0-cp311-abi3-*.whl')
  WHEEL_LIST=$(python3 -m zipfile -l "$WHEEL")
  printf '%s\n' "$WHEEL_LIST" | grep -Eq 'pyrmathroots/_native_pyo3\.abi3\.(so|pyd)' || fail "$WHEEL has no pyrmathroots/_native_pyo3"
  python3 -m venv --system-site-packages target/wheel-venv
  target/wheel-venv/bin/python -m pip install -q --no-deps --no-index "$WHEEL"
  # The installed wheel imports the pyo3 module; the replay runs through it with equal bits.
  (cd target/wheel-run && env -u RICEMATH_ROOTS_LIB -u PYTHONPATH -u PYRMATHROOTS_BACKEND PYTHONDONTWRITEBYTECODE=1 \
    "$ROOT/target/wheel-venv/bin/python" -c 'import pyrmathroots, pyrmathroots._native_pyo3 as m; assert pyrmathroots.BACKEND == "pyo3" and pyrmathroots.bisect is m.bisect, pyrmathroots.BACKEND')
  (cd target/wheel-run && env -u PYTHONPATH -u PYRMATHROOTS_BACKEND PYTHONDONTWRITEBYTECODE=1 \
    RICEMATH_ROOTS_LIB="$ROOT/target/python/release/libricemath_roots_capi.so" \
    RICEMATH_ROOTS_CATALOG="$ROOT/target/python/catalog_results.tsv" \
    "$ROOT/target/wheel-venv/bin/python" -m pytest -q -p no:cacheprovider \
    "$ROOT/python/pyo3/tests/test_replay.py" "$ROOT/python/pyo3/tests/test_backends.py")
  # The ctypes layer of the same wheel still replays with RICEMATH_ROOTS_LIB set.
  (cd target/wheel-run && env -u PYTHONPATH PYRMATHROOTS_BACKEND=ctypes PYTHONDONTWRITEBYTECODE=1 \
    RICEMATH_ROOTS_LIB="$ROOT/target/python/release/libricemath_roots_capi.so" \
    RICEMATH_ROOTS_CATALOG="$ROOT/target/python/catalog_results.tsv" \
    "$ROOT/target/wheel-venv/bin/python" -m pytest -q -p no:cacheprovider "$ROOT/python/tests/test_replay.py")
  # A new environment holds the wheel alone; the four-thread test runs on it, so the difference
  # between the compiled RootsError and the _solvers RootsError shows here before a GitHub build.
  rm -rf target/wheel-threads-venv
  python3 -m venv --system-site-packages target/wheel-threads-venv
  target/wheel-threads-venv/bin/python -m pip install -q --no-deps --no-index "$WHEEL"
  (cd target/wheel-run && env -u PYTHONPATH -u PYRMATHROOTS_BACKEND PYTHONDONTWRITEBYTECODE=1 \
    RICEMATH_ROOTS_LIB="$ROOT/target/python/release/libricemath_roots_capi.so" \
    RICEMATH_ROOTS_CATALOG="$ROOT/target/python/catalog_results.tsv" \
    "$ROOT/target/wheel-threads-venv/bin/python" -m pytest -q -p no:cacheprovider \
    "$ROOT/python/tests/test_threads_four.py" "$ROOT/python/tests/test_error_classes.py" \
    "$ROOT/python/tests/test_gil_probe.py")
fi

step "Python: keep.rs lists every exported C function (tools/gen_keep.py --check)"
python3 -I tools/gen_keep.py --check || fail "python/pyo3/src/keep.rs is not current; run tools/gen_keep.py"

step "Python: free-threaded feature compiles (cargo check, normal Python)"
(cd python/pyo3 && cargo check --offline --locked $J --no-default-features --features free-threaded)

step "Python: source package content, install without a C library, replay"
if ! have maturin >/dev/null; then
  fail "maturin is not installed; source package step"
else
  rm -rf target/sdist-out
  # The licence copies are in python/ here, as the wheel jobs need them; the script must still build.
  bash tools/python/stage_licences.sh || fail "tools/python/stage_licences.sh failed"
  bash tools/python/build_sdist.sh target/sdist-out || fail "tools/python/build_sdist.sh failed"
  for f in LICENSE-MIT LICENSE-APACHE NOTICE; do
    [ -f "python/$f" ] || fail "python/$f was not put back after the source package build"
  done
  python3 -I - target/sdist-out <<'PY' || fail "source package content is wrong"
import sys
import tarfile
from pathlib import Path

archives = list(Path(sys.argv[1]).glob("pyrmathroots-*.tar.gz"))
assert len(archives) == 1, archives
with tarfile.open(archives[0]) as tar:
    names = [m.name.split("/", 1)[1] for m in tar.getmembers() if "/" in m.name]
required = ["src/lib.rs", "capi/src/lib.rs", "python/pyo3/src/lib.rs", "python/pyo3/src/keep.rs",
            "Cargo.toml", "Cargo.lock", "python/pyo3/Cargo.lock", "capi/Cargo.toml",
            "LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]
missing = [name for name in required if name not in names]
twice = sorted({n for n in names if names.count(n) > 1 and n in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")})
banned = [n for n in names if n.endswith((".so", ".dylib", ".dll", ".a", ".lib", ".pyd"))]
if missing or twice or banned:
    sys.exit(f"missing {missing}, listed twice {twice}, binary files {banned}")
PY
  bash tools/python/sdist_install_check.sh target/sdist-out target/python/catalog_results.tsv \
    "$PWD/target/python/release/libricemath_roots_capi.so"
fi

step "wheels workflow: sdist and freethreaded jobs, sdist artifact wheels-sdist, publish needs sdist"
python3 -I - <<'PY' || fail "wheels.yml: sdist or freethreaded job"
import re
from pathlib import Path

text = Path(".github/workflows/wheels.yml").read_text(encoding="utf-8")
jobs = re.split(r"^  (?=[a-z]+:\n)", text.split("\njobs:\n", 1)[1], flags=re.MULTILINE)
by_name = {job.split(":", 1)[0]: job for job in jobs if job.strip()}
errors = []
for name, prefix in (("sdist", "wheels-sdist"), ("freethreaded", "extra-")):
    job = by_name.get(name)
    if job is None:
        errors.append(f"job {name} is missing")
    elif not re.search(r"upload-artifact@.*\n\s+with:\n\s+name: " + re.escape(prefix), job):
        errors.append(f"job {name}: artifact name must start with {prefix}")
publish = by_name.get("publish", "")
if not re.search(r"^    needs:\s*\[\s*wheels\s*,\s*sdist\s*\]\s*$", publish, re.MULTILINE) or "pattern: wheels-*" not in publish:
    errors.append("publish must need wheels and sdist and keep pattern: wheels-*")
if re.search(r"_lib|cp target", by_name.get("sdist", "")):
    errors.append("sdist must not copy a C library")
for name, job in by_name.items():
    if re.search(r"maturin\s+sdist", job):
        errors.append(f"job {name} runs maturin sdist directly; use tools/python/build_sdist.sh")
    if re.search(r"^\s*cp\s+LICENSE", job, re.MULTILINE) and name == "sdist":
        errors.append("sdist job copies a licence file into python/ before the build")
if "tools/python/build_sdist.sh" not in by_name.get("sdist", ""):
    errors.append("sdist job must call tools/python/build_sdist.sh")
if errors:
    raise SystemExit("; ".join(errors))
PY

step "Python: example of docs/python.md, output as in the document"
if command -v python3 >/dev/null 2>&1; then
  mkdir -p target/python
  PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_ROOTS_LIB="$PWD/target/release/libricemath_roots_capi.so" python3 python/examples/example.py > target/python/example.actual
  awk '
    $0 == "<!-- expected output of python/examples/example.py -->" { marker = 1; next }
    marker && $0 == "```text" { block = 1; next }
    block && $0 == "```" { exit }
    block { print }
  ' docs/python.md > target/python/example.expected
  test -s target/python/example.expected
  diff -u target/python/example.expected target/python/example.actual
else
  fail "python3 is not installed; Python example"
fi

step "Python: pyo3 package (python/pyo3): fmt, clippy, build, wheel, tests"
if ! have python3 >/dev/null; then
  fail "python3 is not installed; pyo3 package"
elif PY_INC=$(python3 -c 'import sysconfig; print(sysconfig.get_paths()["include"])'); [ ! -f "$PY_INC/Python.h" ]; then
  fail "Python.h is missing; pyo3 package"
elif ! have maturin >/dev/null; then
  fail "maturin is not installed; pyo3 package"
else
  (
    export CARGO_TARGET_DIR="$PWD/target/pyo3"
    cargo fmt --manifest-path python/pyo3/Cargo.toml --check
    cargo clippy --offline --locked $J --manifest-path python/pyo3/Cargo.toml --all-targets -- -D warnings
    cargo build --offline --locked $J --release --manifest-path python/pyo3/Cargo.toml
    python3 -c 'import shutil; shutil.rmtree("target/pyo3/wheels", ignore_errors=True); shutil.rmtree("target/pyo3/site", ignore_errors=True)'
    (cd python && maturin build --offline --locked --release -j 2 -i python3 -o "$CARGO_TARGET_DIR/wheels")
    python3 -I -m zipfile -e target/pyo3/wheels/*.whl target/pyo3/site
    if python3 -c 'import pytest' 2>/dev/null; then
      PYTHONPATH="$PWD/target/pyo3/site:$PWD/python" PYTHONDONTWRITEBYTECODE=1 RICEMATH_ROOTS_LIB="$PWD/target/python/release/libricemath_roots_capi.so" RICEMATH_ROOTS_CATALOG="$PWD/target/python/catalog_results.tsv" python3 -m pytest -q -p no:cacheprovider python/pyo3/tests
    else
      fail "pytest is not installed; pyo3 package tests"
    fi
  )
fi

export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
PERL_FILES=$(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name Makefile.PL \) | sort)
step "Perl: perl -c and podchecker (perl/)"
for f in $PERL_FILES; do
  perl -Iperl/lib -c "$f"
  if [[ "$f" == *.pm ]]; then
    out=$(podchecker -warnings -warnings "$f" 2>&1) || { printf '%s\n' "$out"; exit 1; }
    if printf '%s\n' "$out" | grep -Eq '\*\*\* (WARNING|ERROR)'; then printf '%s\n' "$out"; exit 1; fi
  fi
done
step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
for f in $PERL_FILES; do
  if grep '## no critic' "$f" | grep -Ev '## no critic \((\w+::)+\w+(, (\w+::)+\w+)*\) -- \S'; then echo "Invalid Perl lint exception: $f"; exit 1; fi
done
if have perlcritic; then perlcritic --profile perl/.perlcriticrc perl/lib perl/t perl/Makefile.PL; fi
step "Perl: perltidy -st shows no change"
if have perltidy; then for f in $PERL_FILES; do perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -; done; fi
step "Perl: tests under prove (FFI::Platypus over the C library)"
if ! perl -MFFI::Platypus=2.00 -e1 2>/dev/null; then
  fail "FFI::Platypus 2.00 is not installed; Perl tests"
elif ! perl -MTest2::V0 -e1 2>/dev/null; then
  fail "Test2::V0 is not installed; Perl tests"
else
  cargo build --offline --locked $J --release -p ricemath-roots-capi --features catalog --target-dir target/python
  cargo run --offline --locked $J --quiet -p ricemath-roots-wasm --features catalog --example catalog_results > target/python/catalog_results.tsv
  RICEMATH_ROOTS_LIB="$PWD/target/python/release/libricemath_roots_capi.so" RICEMATH_ROOTS_CATALOG="$PWD/target/python/catalog_results.tsv" prove -I perl/lib -r perl/t
fi
step "Perl: standalone CPAN tarball smoke test"
python3 -I - "$PWD" <<'PYTHON'
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tarfile
import tempfile

repo = Path(sys.argv[1])
env = dict(os.environ)
for key in list(env):
    if key.startswith("RICEMATH_"):
        del env[key]
# The C gate builds the release library with offline Cargo.
names = (["ricemath_roots_capi.dll", "libricemath_roots_capi.dll"] if sys.platform == "win32"
         else ["libricemath_roots_capi.dylib"] if sys.platform == "darwin"
         else ["libricemath_roots_capi.so"])
library = next(repo / "target/release" / name for name in names
               if (repo / "target/release" / name).is_file())
env["RICEMATH_ROOTS_LIB"] = str(library)
with tempfile.TemporaryDirectory(prefix="roots-cpan-build-") as build, \
     tempfile.TemporaryDirectory(prefix="roots-cpan-test-") as test:
    source = Path(build) / "perl"
    shutil.copytree(repo / "perl", source)
    for command in (["perl", "Makefile.PL"], ["make", "distcheck"], ["make", "dist"]):
        subprocess.run(command, cwd=source, env=env, check=True, timeout=60)
    archive = source / "Math-RiceMath-Roots-v0.2.0.tar.gz"
    with tarfile.open(archive) as tar:
        tar.extractall(test, filter="data")
    unpacked = Path(test) / "Math-RiceMath-Roots-v0.2.0"
    for command in (["perl", "Makefile.PL"], ["make", "test"]):
        subprocess.run(command, cwd=unpacked, env=env, check=True, timeout=60)
PYTHON
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"; PATH="$JS_TOOLS/node_modules/.bin:$PATH"
step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  have node
  node excel/tools/addin.mjs functions-json --check
fi

step "Excel: tsc --strict --noEmit"
have tsc
tsc -p excel/tsconfig.json --noEmit
if [ -d "$JS_TOOLS/node_modules/@types/node" ]; then
  tsc --noEmit --strict --erasableSyntaxOnly --noUncheckedIndexedAccess --verbatimModuleSyntax --allowImportingTsExtensions --allowJs --module esnext --moduleResolution bundler --target es2022 --skipLibCheck --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.ts
fi

step "Excel: eslint (typescript-eslint strict) and prettier --check"
have eslint
have prettier
[ -d "$JS_TOOLS/node_modules/typescript-eslint" ] || fail "required tool typescript-eslint is not installed in $JS_TOOLS"
if grep -rnE 'eslint-disable' excel/src excel/tests excel/*.mjs | grep -vE 'eslint-disable-next-line [@a-z0-9/-]+ -- .+'; then
  fail "eslint-disable without a rule and ' -- <reason>'"
fi
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel

step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  have node
  node excel/tools/addin.mjs check-manifest
fi

step "Excel: custom functions under Node over the wasm module"
have node
[ -f target/wasm/ricemath_roots_wasm.wasm ] || fail "target/wasm/ricemath_roots_wasm.wasm is missing"
RICEMATH_ROOTS_WASM="$PWD/target/wasm/ricemath_roots_wasm.wasm" RICEMATH_ROOTS_RESULTS="$PWD/target/wasm/catalog_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts

step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  have tsc
  node excel/tools/addin.mjs build target/excel/dist
fi

step "R: build the package over the C library and run testthat (r/)"
have R
have Rscript
Rscript -e 'if (!requireNamespace("testthat", quietly = TRUE)) quit(status = 1)' \
  || fail "R package testthat is not installed; R tests"
cargo build --offline --locked $J --release -p ricemath-roots-capi
mkdir -p target/rlib
RICEMATH_ROOTS_INCLUDE="$PWD/capi/include" RICEMATH_ROOTS_LIBDIR="$PWD/target/release" \
  R CMD INSTALL --no-docs --library=target/rlib r
RICEMATH_ROOTS_FIXTURES="$PWD/tests/fixtures/problems.tsv" R_LIBS="$PWD/target/rlib" \
  Rscript -e 'library(testthat); library(ricemathroots); test_dir("r/tests/testthat", stop_on_failure = TRUE)'

step "Java: Java 22 FFM binding, header coverage, fixtures, callbacks, threads and user page"
mkdir -p target/java/classes target/java/javadoc
javac --release 22 -Xlint:all -Werror -d target/java/classes \
  java/src/main/java/com/ricemath/roots/*.java java/src/test/java/com/ricemath/roots/*.java
javadoc --release 22 -Xdoclint:all -Werror -quiet -d target/java/javadoc \
  java/src/main/java/com/ricemath/roots/*.java
for test in CoverageTest PolynomialTest BindingTest ReplayTest SturmTest LoaderTest DocumentationTest SystemTest; do
  java --enable-native-access=ALL-UNNAMED \
    -Dricemath.roots.lib="$PWD/target/python/release/libricemath_roots_capi.so" \
    -cp target/java/classes "com.ricemath.roots.$test" target/python/catalog_results.tsv
done

step "Java: jar with the C library for this platform, replay from the jar with no library setting"
have jar
case "$(uname -m)" in
  x86_64|amd64) JAVA_ARCH=x86_64 ;;
  aarch64|arm64) JAVA_ARCH=aarch64 ;;
  *) fail "unknown machine type for the Java jar: $(uname -m)" ;;
esac
JAVA_PLATFORM="linux-$JAVA_ARCH"
mkdir -p "target/java/jar-stage/native/$JAVA_PLATFORM" target/java/jar-classes
javac --release 22 -Xlint:all -Werror -d target/java/jar-classes java/src/main/java/com/ricemath/roots/*.java
# The jar holds the library with no feature; the catalog library is a second file that only the test loads.
cp target/release/libricemath_roots_capi.so "target/java/jar-stage/native/$JAVA_PLATFORM/"
if nm -D --defined-only "target/java/jar-stage/native/$JAVA_PLATFORM/libricemath_roots_capi.so" | grep -q ' rm_roots_catalog_'; then
  fail "the library of the jar exports a name that starts with rm_roots_catalog_"
fi
jar --create --file target/java/ricemath-roots-gate.jar -C target/java/jar-classes . -C target/java/jar-stage native
python3 -I tools/java/stage_jar_replay.py target/java/jar-stage-test/ReplayTest.java
javac --release 22 -Xlint:all -Werror -cp target/java/ricemath-roots-gate.jar -d target/java/jar-test-classes \
  target/java/jar-stage-test/ReplayTest.java
env -u RICEMATH_ROOTS_LIB java --enable-native-access=ALL-UNNAMED \
  -Dricemath.roots.catalog=target/python/release/libricemath_roots_capi.so \
  -cp target/java/jar-test-classes:target/java/ricemath-roots-gate.jar \
  com.ricemath.roots.ReplayTest target/python/catalog_results.tsv

python3 -I tools/java/check_maven_replay.py
python3 -I tools/java/check_maven_replay.py --self-test

step "Kotlin: package over the Java classes, warnings as errors, header coverage, replay, errors and user page"
have kotlinc
KOTLIN_STDLIB="$(dirname "$(readlink -f "$(command -v kotlinc)")")/../lib/kotlin-stdlib.jar"
[ -f "$KOTLIN_STDLIB" ] || fail "kotlin-stdlib.jar not found next to kotlinc"
mkdir -p target/kotlin/classes
kotlinc -Werror -jvm-target 22 -cp "target/java/classes:$KOTLIN_STDLIB" -d target/kotlin/classes \
  kotlin/src/main/kotlin/com/ricemath/roots/kotlin/*.kt kotlin/src/test/kotlin/com/ricemath/roots/kotlin/*.kt \
  kotlin/src/test/kotlin/com/ricemath/roots/*.kt
for test in coverage errors systems "replay target/python/catalog_results.tsv" documentation; do
  # shellcheck disable=SC2086
  java --enable-native-access=ALL-UNNAMED \
    -Dricemath.roots.lib="$PWD/target/python/release/libricemath_roots_capi.so" \
    -cp "target/java/classes:target/kotlin/classes:$KOTLIN_STDLIB" com.ricemath.roots.kotlin.TestMainKt $test
done

step "Android JNI layer on the JVM: generated C file current, cc -Werror, kotlinc -Werror, java -Xcheck:jni tests"
python3 -I tools/gen_jni.py --check || fail "android/ is not current; run tools/gen_jni.py"
have cc
have kotlinc
bash tools/android_jni.sh

step "PHP: php -l, header coverage, replay, loader, callbacks and user page (php/)"
have php
php -r 'exit(version_compare(PHP_VERSION, "8.2.0", ">=") && extension_loaded("ffi") ? 0 : 1);' \
  || fail "PHP 8.2 or newer with the ffi extension is required"
for f in $(find php -name '*.php' | sort); do php -l "$f" >/dev/null; done
for test in CoverageTest BindingTest SystemTest ReplayTest LoaderTest DocumentationTest InstallTest; do
  RICEMATH_ROOTS_LIB="$PWD/target/python/release/libricemath_roots_capi.so" \
    php -d ffi.enable=1 "php/tests/$test.php" target/python/catalog_results.tsv
done

step "C#: build with no package source, format check, header coverage, replay, callbacks, threads"
have dotnet
mkdir -p target/python target/csharp
cargo build --offline --locked $J --release -p ricemath-roots-capi --features catalog --target-dir target/python
cargo run --offline --locked $J --quiet -p ricemath-roots-wasm --features catalog --example catalog_results > target/python/catalog_results.tsv
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1
dotnet restore csharp/tests/RiceMath.Roots.Tests.csproj --configfile csharp/nuget.config
dotnet build csharp/tests/RiceMath.Roots.Tests.csproj --no-restore -c Release -warnaserror
dotnet format csharp/tests/RiceMath.Roots.Tests.csproj --verify-no-changes --no-restore
dotnet target/csharp/bin/RiceMath.Roots.Tests/Release/net10.0/RiceMath.Roots.Tests.dll \
  target/python/catalog_results.tsv capi/include/ricemath_roots.h csharp/README.md \
  "$PWD/target/python/release/libricemath_roots_capi.so"

step "Visual Basic: VB.NET over the C# assembly (warnings as errors), header coverage, replay, example, VBA module from the header"
have dotnet
python3 -I tools/vb/gen_vba.py --check
dotnet restore vb/net/tests/RiceMath.Roots.Vb.Tests.vbproj --configfile csharp/nuget.config
dotnet restore vb/net/example/Example.vbproj --configfile csharp/nuget.config
dotnet build vb/net/tests/RiceMath.Roots.Vb.Tests.vbproj --no-restore -c Release -warnaserror
dotnet build vb/net/example/Example.vbproj --no-restore -c Release -warnaserror
dotnet target/vb/bin/RiceMath.Roots.Vb.Tests/Release/net10.0/RiceMath.Roots.Vb.Tests.dll \
  target/python/catalog_results.tsv capi/include/ricemath_roots.h vb/README.md \
  "$PWD/target/python/release/libricemath_roots_capi.so"
RICEMATH_ROOTS_LIB="$PWD/target/python/release/libricemath_roots_capi.so" \
  dotnet target/vb/bin/Example/Release/net10.0/Example.dll > target/vb/example_output.txt
python3 -I tools/vb/check_example.py vb/README.md vb/net/example/Program.vb target/vb/example_output.txt

step "C#: pack for this platform, check the package fields, replay from the package alone"
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) CS_RID=linux-x64; CS_FILE=libricemath_roots_capi.so ;;
  Linux-aarch64 | Linux-arm64) CS_RID=linux-arm64; CS_FILE=libricemath_roots_capi.so ;;
  Darwin-x86_64) CS_RID=osx-x64; CS_FILE=libricemath_roots_capi.dylib ;;
  Darwin-arm64) CS_RID=osx-arm64; CS_FILE=libricemath_roots_capi.dylib ;;
  *) fail "C# package: no runtime id for $(uname -s)-$(uname -m)" ;;
esac
CS_VERSION=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
python3 -I - "$CS_VERSION" <<'PY'
import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

cargo = sys.argv[1]
errors = []
props = {}
for group in ET.parse("csharp/src/RiceMath.Roots.csproj").getroot().iter("PropertyGroup"):
    for node in group:
        props[node.tag] = (node.text or "").strip()
for field, want in [("PackageId", "RiceMath.Roots"), ("Version", cargo),
                    ("PackageLicenseExpression", "MIT OR Apache-2.0"),
                    ("PackageProjectUrl", "https://ricemath.com"),
                    ("PackageReadmeFile", "README.md")]:
    if props.get(field) != want:
        errors.append(f"csproj {field} is {props.get(field)!r}, want {want!r}")
for field in ["Description", "RepositoryUrl", "GenerateDocumentationFile"]:
    if not props.get(field):
        errors.append(f"csproj lacks {field}")
if "PackageReference" in Path("csharp/src/RiceMath.Roots.csproj").read_text(encoding="utf-8"):
    errors.append("csproj must have no package dependency")

flow = Path(".github/workflows/nuget.yml").read_text(encoding="utf-8")
if "tags: ['v*']" not in flow:
    errors.append("nuget.yml: trigger must be the v* tag")
for banned in ["nuget push", "NUGET_API_KEY", "secrets.", "environment:"]:
    if banned in flow:
        errors.append(f"nuget.yml: must not publish or hold a key ({banned})")
if "name: nuget-package" not in flow:
    errors.append("nuget.yml: must upload the artifact nuget-package")
for number, line in enumerate(flow.splitlines(), 1):
    match = re.search(r"uses:\s*(\S+)", line)
    if match:
        ref = match.group(1)
        if ref.startswith("ricemath/") or "/.github/workflows/" in ref:
            errors.append(f"nuget.yml:{number}: uses names a workflow of another repository")
        if not re.fullmatch(r"[^@]+@[0-9a-f]{40}", ref):
            errors.append(f"nuget.yml:{number}: action is not pinned to a full commit id")
for error in errors:
    print("ERROR:", error, file=sys.stderr)
if errors:
    sys.exit(1)
print("csproj and nuget.yml OK, version", cargo)
PY
rm -rf target/csharp/native
mkdir -p "target/csharp/native/$CS_RID/native"
cp "target/python/release/$CS_FILE" "target/csharp/native/$CS_RID/native/"
bash csharp/pack.sh target/csharp/native || fail "C# package: csharp/pack.sh failed"

step "Swift: package build (warnings are errors), header coverage, replay, errors, callbacks, threads, user page example"
have swift
mkdir -p target/python target/swift
cargo build --offline --locked $J --release -p ricemath-roots-capi --features catalog --target-dir target/python
cargo run --offline --locked $J --quiet -p ricemath-roots-wasm --features catalog --example catalog_results > target/python/catalog_results.tsv
SW_LIB="$PWD/target/python/release"
SW_FLAGS=(--package-path swift --scratch-path "$PWD/target/swift" -Xlinker "-L$SW_LIB" -Xlinker -rpath -Xlinker "$SW_LIB")
SW_WARN=(-Xswiftc -warnings-as-errors)
RICEMATH_ROOTS_REPO="$PWD" RICEMATH_ROOTS_CATALOG="$PWD/target/python/catalog_results.tsv" \
  RICEMATH_ROOTS_LIB="$SW_LIB/libricemath_roots_capi.so" nice -n 10 swift test "${SW_FLAGS[@]}" "${SW_WARN[@]}" 2>&1 | tee target/swift/test.out
# A skipped test or a run with no executed test is a failure: the gate may not be green with no Swift test run.
python3 -I - target/swift/test.out <<'PY2'
import re, sys
text = open(sys.argv[1], encoding="utf-8").read()
if re.search(r"\bskipped\b", text, re.IGNORECASE):
    sys.exit("ERROR: the Swift tests have a skipped test")
m = re.findall(r"Executed (\d+) tests?", text)
if not m or int(m[-1]) == 0:
    sys.exit("ERROR: the Swift tests executed no test")
PY2
nice -n 10 swift run "${SW_FLAGS[@]}" "${SW_WARN[@]}" RiceMathRootsExample > target/swift/example.out
python3 -I - target/swift/example.out <<'PY'
# The Swift block and the text block of the example in swift/README.md must equal the example program and its output.
import re
import sys
from pathlib import Path

page = Path("swift/README.md").read_text(encoding="utf-8")
code = Path("swift/Sources/RiceMathRootsExample/main.swift").read_text(encoding="utf-8").strip()
blocks = re.findall(r"```swift\n(.*?)\n```", page, re.DOTALL)
if code not in [b.strip() for b in blocks]:
    sys.exit("ERROR: swift/README.md does not show swift/Sources/RiceMathRootsExample/main.swift")
want = re.search(r"Output:\n\n```text\n(.*?)\n```", page, re.DOTALL)
got = Path(sys.argv[1]).read_text(encoding="utf-8").strip()
if not want or want.group(1).strip() != got:
    sys.exit("ERROR: the output of the Swift example differs from swift/README.md: " + got)
PY

step "Blood: native port, no host access; check, tests, lint and replay with the same bits as the Rust library (blood/)"
have blood
mkdir -p target/python
cargo build --offline --locked $J --release -p ricemath-roots-capi --features catalog --target-dir target/python
cargo run --offline --locked $J --quiet -p ricemath-roots-wasm --features catalog --example catalog_results > target/python/catalog_results.tsv
# Work on a copy, so that the store of the compiler and the C library stay out of the source folder.
BLOOD_WORK="$PWD/target/blood/work"
rm -rf target/blood
mkdir -p target/blood
cp -R blood "$BLOOD_WORK"
rm -rf "$BLOOD_WORK/.blood" "$BLOOD_WORK"/*/.blood
mkdir -p "$BLOOD_WORK/check/vendor/lib"
cp target/python/release/libricemath_roots_capi.so "$BLOOD_WORK/check/vendor/lib/"
# No download of a compiler or a package, and at most 8 GiB of address space for the compiler.
blood_offline() {
  (cd "$BLOOD_WORK" && ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood "$@")
}
blood_offline check
blood_offline test 2>&1 | tee target/blood/test.out
python3 -I - target/blood/test.out <<'PY'
# Every test in the sources must run and pass: no refused, skipped or missing test. The library asks for no
# host access, calls no C code and has no dependency.
import re
import sys
from pathlib import Path

text = Path(sys.argv[1]).read_text(encoding="utf-8")
written = sum(len(re.findall(r'^\s*test "', p.read_text(encoding="utf-8"), re.M)) for p in Path("blood").rglob("*.blood"))
counts = {k: int(v) for k, v in re.findall(r"\b(picked|executed|passed|failed|skipped|refused)=(\d+)", text)}
want = {"picked": written, "executed": written, "passed": written, "failed": 0, "skipped": 0, "refused": 0}
if written == 0 or counts != want:
    sys.exit(f"ERROR: Blood tests: got {counts}, want {want}")
version = re.search(r'^version = "([^"]*)"', Path("Cargo.toml").read_text(encoding="utf-8"), re.M).group(1)
package = Path("blood/roots/package.blood").read_text(encoding="utf-8")
if f'version: "{version}"' not in package or "caps: []" not in package or re.search(r"\b(ffi|deps|test_deps)\b", package):
    sys.exit(f"ERROR: blood/roots/package.blood needs version {version} and caps: [], and no ffi or dependency")
# The bits of these functions of the Blood standard library differ from the Rust library.
names = "exp exp2 expm1 ln log1p log2 log10 pow sin cos sin_cos tan asin acos atan atan2 sinh cosh tanh cbrt hypot erf erfc fma"
for path in Path("blood/roots").glob("*.blood"):
    code = re.sub(r"//.*", "", path.read_text(encoding="utf-8"))
    found = re.findall(rf"\.(?:{names.replace(' ', '|')})\b", code)
    if found:
        sys.exit(f"ERROR: {path} uses {found[0]} of the Blood standard library")
if not re.search(r'toolchain: "\d+\.\d+\.\d+"', Path("blood/workspace.blood").read_text(encoding="utf-8")):
    sys.exit("ERROR: blood/workspace.blood does not pin the compiler version")
PY
blood_offline lint
blood_offline build check.main -o "$PWD/target/blood/replay"
blood_replay() { LD_LIBRARY_PATH="$BLOOD_WORK/check/vendor/lib" target/blood/replay "$1"; }
blood_replay target/python/catalog_results.tsv
# The replay must see a fault: a missing line, an extra line and one changed bit.
awk -F'\t' '!($1 == "R" && $4 == "bisect" && !n++)' target/python/catalog_results.tsv > target/blood/missing.tsv
awk -F'\t' '{ print } $1 == "E" && !n++ { print }' target/python/catalog_results.tsv > target/blood/extra.tsv
awk 'BEGIN { FS = OFS = "\t" } $1 == "R" && $4 == "ridders" && $5 == 0 && !n++ { $6 = ($6 ~ /0$/) ? substr($6, 1, length($6) - 1) "1" : substr($6, 1, length($6) - 1) "0" } { print }' \
  target/python/catalog_results.tsv > target/blood/changed.tsv
for bad in missing extra changed; do
  if blood_replay "target/blood/$bad.tsv" > "target/blood/$bad.out" 2>&1; then fail "the Blood replay accepts the table $bad.tsv"; fi
  grep -q "^ERROR: the Blood functions and the table" "target/blood/$bad.out" || fail "the Blood replay of $bad.tsv stopped for another reason"
done
blood_offline build example.main -o "$PWD/target/blood/example"
target/blood/example > target/blood/example.out
python3 -I - target/blood/example.out <<'PY'
# The Blood block and the text block of the example in blood/README.md must equal the example program and its output.
import re
import sys
from pathlib import Path

page = Path("blood/README.md").read_text(encoding="utf-8")
code = Path("blood/example/main.blood").read_text(encoding="utf-8").strip()
if code not in [b.strip() for b in re.findall(r"```blood\n(.*?)\n```", page, re.DOTALL)]:
    sys.exit("ERROR: blood/README.md does not show blood/example/main.blood")
want = re.search(r"Output:\n\n```text\n(.*?)\n```", page, re.DOTALL)
got = Path(sys.argv[1]).read_text(encoding="utf-8").strip()
if not want or want.group(1).strip() != got:
    sys.exit("ERROR: the output of the Blood example differs from blood/README.md: " + got)
version = re.search(r'toolchain: "([^"]+)"', Path("blood/workspace.blood").read_text(encoding="utf-8")).group(1)
if f"tested with Blood {version} only" not in page:
    sys.exit(f"ERROR: blood/README.md does not name the pinned compiler version {version}")
PY

step "Java: pom.xml fields and version, maven.yml publish rules (standard-library check)"
python3 -I - <<'PY'
import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

NS = "{http://maven.apache.org/POM/4.0.0}"
root = ET.parse("java/pom.xml").getroot()
cargo = re.search(r'^version = "([^"]*)"', Path("Cargo.toml").read_text(encoding="utf-8"), re.M).group(1)


def text(path):
    node = root.find(path)
    return None if node is None else (node.text or "").strip()


errors = []
for field, want in [("groupId", "com.ricemath"), ("artifactId", "ricemath-roots"), ("version", cargo),
                    ("url", "https://ricemath.com")]:
    if text(NS + field) != want:
        errors.append(f"pom.xml {field} is {text(NS + field)!r}, want {want!r}")
for field in ["name", "description", "scm/url", "scm/connection", "developers/developer/name"]:
    if not text("/".join(NS + part for part in field.split("/"))):
        errors.append(f"pom.xml lacks {field}")
names = sorted(t.text for t in root.iter(NS + "license") for t in t.findall(NS + "name"))
if len(names) != 2 or not any("MIT" in n for n in names) or not any("Apache" in n for n in names):
    errors.append("pom.xml must list the MIT and Apache-2.0 licences")
if root.find(NS + "dependencies") is not None:
    errors.append("pom.xml must have no dependency")
plugins = {t.text for t in root.iter(NS + "artifactId")}
for plugin in ["maven-source-plugin", "maven-javadoc-plugin"]:
    if plugin not in plugins:
        errors.append(f"pom.xml lacks {plugin}")

flow = Path(".github/workflows/maven.yml").read_text(encoding="utf-8")
if "tags: ['v*']" not in flow:
    errors.append("maven.yml: trigger must be the v* tag")
if "environment: maven-central" not in flow:
    errors.append("maven.yml: publish needs environment maven-central")
if "startsWith(github.ref, 'refs/tags/v')" not in flow:
    errors.append("maven.yml: publish must require a v* tag")
for number, line in enumerate(flow.splitlines(), 1):
    match = re.search(r"uses:\s*(\S+)", line)
    if match:
        ref = match.group(1)
        if ref.startswith("ricemath/") or "/.github/workflows/" in ref:
            errors.append(f"maven.yml:{number}: uses names a workflow of another repository")
        if not re.fullmatch(r"[^@]+@[0-9a-f]{40}", ref):
            errors.append(f"maven.yml:{number}: action is not pinned to a full commit id")
for error in errors:
    print("ERROR:", error, file=sys.stderr)
if errors:
    sys.exit(1)
print("pom.xml and maven.yml OK, version", cargo)
PY


step "XLL: capi static library (windows-gnu)"
XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
# A missing tool or Rust target fails the step and names what is missing.
xll_need() {
  have "$XLL_CC"; have clang-tidy; have cppcheck; have wine
  [ -d "$(rustc --print sysroot)/lib/rustlib/$XLL_TARGET" ] || fail "required Rust target $XLL_TARGET is not installed"
}
xll_need
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -Icapi/include -Iexcel-xll/src"
XLL_LIB="target/$XLL_TARGET/release/libricemath_roots_capi.a"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-roots-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
XLL_NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-roots-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p' | tail -1)
[ -n "$XLL_NATIVE" ] || XLL_NATIVE="-lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt"
# shellcheck disable=SC2086
$XLL_CC $XLL_FLAGS -shared -static-libgcc excel-xll/src/xll.c "$XLL_LIB" $XLL_NATIVE -o target/xll/ricemath_roots.xll
# shellcheck disable=SC2086
$XLL_CC $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c excel-xll/tests/docs.c "$XLL_LIB" $XLL_NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
XLL_SYSROOT="$($XLL_CC -print-sysroot 2>/dev/null)"
XLL_INC=/usr/x86_64-w64-mingw32/include
[ -d "$XLL_SYSROOT/mingw/include" ] && XLL_INC="$XLL_SYSROOT/mingw/include"
[ -d "$XLL_INC" ] || fail "mingw-w64 include folder not found"
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/docs.c -- --target=x86_64-w64-mingw32 -isystem "$XLL_INC" -std=c11 -Icapi/include -Iexcel-xll/src
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/docs.c
step "XLL: UDF harness under wine"
cargo run --offline --locked $J --quiet -p ricemath-roots-wasm --features catalog --example catalog_results > target/xll/fixture_results.tsv
mkdir -p target/xll/wine target/xll/run
env -u WAYLAND_DISPLAY XDG_RUNTIME_DIR="$PWD/target/xll/run" TMPDIR="$PWD/target/xll/run" WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_roots.xll target/xll/fixture_results.tsv tests/fixtures

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
step "Exact numbers: no rounded decimal text in the files of tools/exact_scope.txt"
python3 -I tools/check_exact_numbers.py --self-test
python3 -I tools/check_exact_numbers.py
step "User pages: function sections, plain words, Languages line, footer (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py
printf '\nGATE GREEN\n'
