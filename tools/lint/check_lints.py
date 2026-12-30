"""Check lint standard v1 configuration and counted exception baselines."""

import argparse
import io
import json
import re
import shutil
import subprocess
import tempfile
import tokenize
import tomllib
from collections import Counter
from collections.abc import Callable, Iterator
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
LintTable = dict[str, str | dict[str, str | int]]
Fault = Callable[[str, str], None]
RUST = [
    "rust_2018_idioms",
    "missing_docs",
    "missing_debug_implementations",
    "unreachable_pub",
    "trivial_casts",
    "trivial_numeric_casts",
    "unused_qualifications",
    "unsafe_op_in_unsafe_fn",
]
CLIPPY = [
    "all",
    "pedantic",
    "many_single_char_names",
    "allow_attributes",
    "allow_attributes_without_reason",
    "cognitive_complexity",
    "dbg_macro",
    "expect_used",
    "float_cmp_const",
    "indexing_slicing",
    "lossy_float_literal",
    "multiple_unsafe_ops_per_block",
    "panic",
    "print_stderr",
    "print_stdout",
    "std_instead_of_core",
    "todo",
    "undocumented_unsafe_blocks",
    "unimplemented",
    "unreachable",
    "unwrap_used",
]
TEXTS = {
    ".cargo/config.toml": """[env]
CLIPPY_CONF_DIR = { value = "tools/lint", relative = true }
""",
    "tools/lint/clippy.toml": """cognitive-complexity-threshold = 20
too-many-lines-threshold = 80
too-many-arguments-threshold = 8
allow-unwrap-in-tests = true
allow-expect-in-tests = true
allow-panic-in-tests = true
allow-indexing-slicing-in-tests = true
allow-print-in-tests = true
""",
    "tools/lint/ruff.toml": """line-length = 100
[lint]
select = ["ALL"]
ignore = ["D203", "D213", "COM812", "ISC001", "N802", "N803", """
    """"N806", "PLR2004", "CPY001", "INP001", "S101", "T201"]
""",
    "tools/lint/clang-tidy.yaml": """Checks: '-*,bugprone-*,cert-*,clang-analyzer-*,"""
    """performance-*,portability-*,"""
    """readability-*,-bugprone-easily-swappable-parameters,"""
    """-readability-identifier-length,-readability-magic-numbers,"""
    """-readability-math-missing-parentheses,-readability-uppercase-literal-suffix,"""
    """-cert-err33-c,"""
    """-clang-analyzer-security.insecureAPI.DeprecatedOrUnsafeBufferHandling'
WarningsAsErrors: '*'
HeaderFilterRegex: 'capi/'
CheckOptions:
  readability-function-cognitive-complexity.Threshold: 20
  readability-function-size.LineThreshold: 80
""",
}
OPTIONS: dict[str, bool | str | list[str]] = dict.fromkeys(
    [
        "strict",
        "allowJs",
        "checkJs",
        "noEmit",
        "noUnusedLocals",
        "noUnusedParameters",
        "noImplicitReturns",
        "noFallthroughCasesInSwitch",
        "exactOptionalPropertyTypes",
        "noImplicitOverride",
    ],
    True,
)
OPTIONS.update(
    target="es2022", lib=["es2022", "dom"], module="nodenext", moduleResolution="nodenext", types=[]
)
SKIP = {"target", ".git", "node_modules", "__pycache__"}
GENERATED = "vendor/generated/"  # copies linted in their own repository; never counted here
ATTRIBUTE = re.compile(r"#!?\s*\[(.*?)\]", re.DOTALL)
EXPECT = re.compile(r"\bexpect\s*\((.*?)\)", re.DOTALL)
MARKER = re.compile(r"\bNOLINT(?:NEXTLINE)?\b|\bcppcheck-suppress\b|//nolint:")


def files(root: Path) -> Iterator[Path]:
    """Walk source files without descending into build or dependency trees."""
    for path in sorted(root.iterdir()):
        if path.name in SKIP or path.is_symlink():
            continue
        if path.is_dir():
            yield from files(path)
        elif path.is_file():
            yield path


def normalized(text: str) -> list[str]:
    """Ignore blank lines and full-line comments in configuration texts."""
    return [
        line.strip()
        for line in text.splitlines()
        if line.strip() and not line.lstrip().startswith("#")
    ]


def rust_table(names: list[str]) -> LintTable:
    """Build the required Rust lint table."""
    return {
        name: {"level": "deny", "priority": -1} if name == "rust_2018_idioms" else "deny"
        for name in names
    }


def clippy_table() -> LintTable:
    """Build the required Clippy lint table."""
    table: LintTable = dict.fromkeys(CLIPPY, "deny")
    for group in ("all", "pedantic"):
        table[group] = {"level": "deny", "priority": -1}
    table["many_single_char_names"] = "allow"
    return table


def read(root: Path, path: str) -> str:
    """Read a repository configuration as UTF-8."""
    return (root / path).read_text(encoding="utf-8")


def check_cargo(root: Path, fault: Fault) -> None:
    """Check workspace lint tables and inheritance."""
    cargo = tomllib.loads(read(root, "Cargo.toml"))
    expected = {"rust": rust_table(RUST), "clippy": clippy_table()}
    tables = cargo["workspace"].get("lints", {})
    if tables != expected or any(
        list(tables.get(group, {})) != list(table) for group, table in expected.items()
    ):
        fault("Cargo.toml", "workspace lint tables differ from standard v1")
    for name in [".", *cargo["workspace"]["members"]]:
        path = (Path(name) / "Cargo.toml").as_posix()
        if tomllib.loads(read(root, path)).get("lints") != {"workspace": True}:
            fault(path, "must inherit workspace lints without local tables")


def check_unsafe(root: Path, fault: Fault) -> None:
    """Require the crate-level unsafe policy and sole SIMD exception."""
    lib = read(root, "src/lib.rs")
    exceptions = [
        path
        for path in (root / "src").rglob("*.rs")
        for _ in re.finditer(r"expect\s*\(\s*unsafe_code\b", path.read_text())
    ]
    simd_exception = re.search(
        r'#\[cfg\(feature = "simd"\)\]\s*'
        r'#\[cfg_attr\(\s*any\(\s*target_arch = "x86_64"\s*,\s*'
        r'target_arch = "aarch64"\s*\),\s*expect\(\s*unsafe_code,\s*'
        r'reason = "[^"]+"\s*\)\s*\)\]\s*mod simd;',
        lib,
    )
    if not (
        '#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]' in lib
        and '#![cfg_attr(feature = "simd", deny(unsafe_code))]' in lib
        and "#![deny(unsafe_code)]" not in lib
        and len(exceptions) == 1
        and exceptions[0] == root / "src/lib.rs"
        and simd_exception
    ):
        fault("src/lib.rs", "requires feature-gated forbid/deny with one SIMD exception")


def check_configs(root: Path, fault: Fault) -> None:
    """Check the exact shared lint configurations."""
    for path, expected_text in TEXTS.items():
        if normalized(read(root, path)) != normalized(expected_text):
            fault(path, "configuration differs from standard v1")
    config = json.loads(read(root, "tools/lint/tsconfig.lint.json"))
    if config.get("compilerOptions") != OPTIONS or config.get("include") != [
        "../../wasm/js/*.js",
        "../../wasm/js/*.d.ts",
    ]:
        fault("tools/lint/tsconfig.lint.json", "configuration differs from standard v1")


def rust_exceptions(text: str, rel: str, fault: Fault) -> int:
    """Count Rust expectations and validate their required reasons."""
    count = 0
    for attribute in ATTRIBUTE.findall(text):
        if re.search(r"\ballow\s*\(", attribute):
            fault(rel, "allow attribute is forbidden")
        for expectation in EXPECT.findall(attribute):
            if not re.search(r'\breason\s*=\s*"', expectation):
                fault(rel, "expect attribute needs a reason string")
            names = expectation.split("reason", 1)[0]
            count += len(re.findall(r"(?:\w+::)*\w+", names))
    return count


def source_counts(root: Path, fault: Fault) -> Counter[str]:
    """Collect source exception counts without traversing build trees."""
    counts: Counter[str] = Counter()
    for path in files(root):
        rel = path.relative_to(root).as_posix()
        if ("/" + rel).find("/" + GENERATED) >= 0:
            continue
        if path.suffix not in {".rs", ".py", ".c", ".h", ".js", ".mjs", ".ts", ".cpp", ".go"}:
            continue
        text = path.read_text(encoding="utf-8")
        if path.suffix == ".rs":
            counts[rel] += rust_exceptions(text, rel, fault)
        if path.suffix == ".py" and re.search(r"#\s*noqa\b", text):
            fault(rel, "inline noqa is forbidden")
        if path.suffix == ".py":
            comments = (
                token.string
                for token in tokenize.generate_tokens(io.StringIO(text).readline)
                if token.type == tokenize.COMMENT
            )
            counts[rel] += sum(len(MARKER.findall(comment)) for comment in comments)
        else:
            counts[rel] += len(MARKER.findall(text))
    return counts


def check_baseline(root: Path, counts: Counter[str], fault: Fault) -> None:
    """Compare counted exceptions with the committed baseline."""
    baseline = {}
    for line in read(root, "tools/lint/baseline.txt").splitlines():
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        name, count = line.split()
        if name in baseline or int(count) <= 0:
            fault("tools/lint/baseline.txt", "duplicate or nonpositive count")
        baseline[name] = int(count)
    actual = {name: count for name, count in counts.items() if count}
    for name in sorted(actual.keys() | baseline.keys()):
        if actual.get(name, 0) != baseline.get(name, 0):
            fault(name, "exception count differs from baseline")


def check_ruff(root: Path, fault: Fault) -> None:
    """Verify that Ruff suppressions match the observed diagnostics."""
    ruff = tomllib.loads(read(root, "tools/lint/ruff-baseline.toml"))
    if (
        set(ruff) != {"extend", "lint"}
        or ruff["extend"] != "ruff.toml"
        or set(
            ruff["lint"],
        )
        != {"extend-per-file-ignores"}
    ):
        fault("tools/lint/ruff-baseline.toml", "invalid baseline structure")
    else:
        pairs = {
            (name, code)
            for name, codes in ruff["lint"]["extend-per-file-ignores"].items()
            for code in codes
        }
        if shutil.which("ruff"):
            result = subprocess.run(
                [
                    "/usr/bin/env",
                    "ruff",
                    "check",
                    "--config",
                    "tools/lint/ruff.toml",
                    "--output-format",
                    "json",
                    "tools",
                    "tests",
                ],
                cwd=root,
                capture_output=True,
                text=True,
                check=False,
            )
            if result.returncode not in {0, 1}:
                fault("tools/lint/ruff-baseline.toml", "ruff failed: " + result.stderr.strip())
            else:
                observed = {
                    (Path(row["filename"]).relative_to(root).as_posix(), row["code"])
                    for row in json.loads(result.stdout)
                }
                if pairs != observed:
                    fault("tools/lint/ruff-baseline.toml", "ruff pairs differ from baseline")


def check(root: Path) -> list[str]:
    """Return every configuration, attribute, and baseline fault."""
    faults: list[str] = []

    def fault(path: str, message: str) -> None:
        faults.append(f"check_lints: {path}: {message}")

    try:
        check_cargo(root, fault)
        check_unsafe(root, fault)
        check_configs(root, fault)
        counts = source_counts(root, fault)
        check_baseline(root, counts, fault)
        check_ruff(root, fault)
    except (OSError, ValueError, KeyError, TypeError) as error:
        fault("configuration", str(error))
    return faults


def vendor_probe_problem(root: Path) -> str | None:
    """Report a vendor/generated probe that changes the counts or the faults."""
    if any(rel.startswith(GENERATED) for rel in source_counts(root, lambda _p, _m: None)):
        return f"check_lints: {GENERATED} file was counted"
    if check(root):
        return "check_lints: a vendor/generated file with an allow attribute was faulted"
    return None


def self_test() -> list[str]:
    """Given a valid copy, reject each forbidden mutation independently."""
    with tempfile.TemporaryDirectory(prefix="roots-lints-") as directory:
        root = Path(directory) / "repo"
        shutil.copytree(ROOT, root, ignore=shutil.ignore_patterns(*SKIP))
        faults = check(root)
        if faults:
            return faults
        probe = root / GENERATED / "probe" / "lib.rs"
        probe.parent.mkdir(parents=True)
        probe.write_text("#[allow(dead_code)]\nfn probe() {}\n//nolint:probe\n", encoding="utf-8")
        problem = vendor_probe_problem(root)
        probe.unlink()
        if problem:
            return [problem]
        invalid_simd = [
            ("x86_64 alone", 'target_arch = "x86_64"'),
            ("aarch64 alone", 'target_arch = "aarch64"'),
            (
                "another architecture",
                ('any(target_arch = "x86_64", target_arch = "aarch64", '
                 'target_arch = "arm")'),
            ),
            (
                "reversed order",
                'any(target_arch = "aarch64", target_arch = "x86_64")',
            ),
            ("no condition", ""),
        ]
        for label, condition in invalid_simd:
            original = (root / "src/lib.rs").read_text(encoding="utf-8")
            replacement = (
                f'#[cfg_attr({condition}, expect(unsafe_code, reason = "probe"))]'
                if condition
                else '#[cfg_attr(expect(unsafe_code, reason = "probe"))]'
            )
            updated = re.sub(
                r"#\[cfg_attr\(.*?\)\]\s*mod simd;",
                replacement + "\nmod simd;",
                original,
                count=1,
                flags=re.DOTALL,
            )
            (root / "src/lib.rs").write_text(updated, encoding="utf-8")
            if not check(root):
                return [f"check_lints: SIMD self-test accepted {label}"]
            (root / "src/lib.rs").write_text(original, encoding="utf-8")

        mutations = [
            (
                "src/lib.rs",
                lambda text: text.replace('#[cfg(feature = "simd")]\n', "", 1),
            ),
            (
                "src/lib.rs",
                lambda text: text.replace(
                    '#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]',
                    "#![deny(unsafe_code)]",
                ).replace('#![cfg_attr(feature = "simd", deny(unsafe_code))]\n', ""),
            ),
            (
                "src/lib.rs",
                lambda text: text.replace(
                    '#![cfg_attr(feature = "simd", deny(unsafe_code))]\n', ""
                ),
            ),
            (
                "src/batch.rs",
                lambda text: (
                    text + '\n#[expect(unsafe_code, reason = "probe")]\nfn lint_probe() {}\n'
                ),
            ),
            (
                "go/internal/fixture/fixture.go",
                lambda text: text + "\n//nolint:lint_probe // baseline probe\n",
            ),
            ("src/lib.rs", lambda text: text + "\n#[allow(dead_code)]\nfn lint_probe() {}\n"),
            (
                "Cargo.toml",
                lambda text: text.replace(
                    'pedantic = { level = "deny", priority = -1 }', 'pedantic = "warn"'
                ),
            ),
            (
                "src/lib.rs",
                lambda text: (
                    text + '\n#[expect(clippy::unwrap_used, reason = "x")]\nfn lint_probe() {}\n'
                ),
            ),
            (
                "src/lib.rs",
                lambda text: text.replace(
                    "mod simd;",
                    'mod simd;\n#[expect(unsafe_code, reason = "second")]\nmod extra;',
                ),
            ),
            (
                "src/lib.rs",
                lambda text: text.replace(
                    (
                        'reason = "SIMD kernels: std::arch intrinsics, scalar kernels '
                        'are the reference"'
                    ),
                    "",
                ),
            ),
            (
                "src/lib.rs",
                lambda text: text.replace("mod simd;", "mod other;", 1),
            ),
        ]
        for path, mutate in mutations:
            target = root / path
            original = target.read_text(encoding="utf-8")
            target.write_text(mutate(original), encoding="utf-8")
            mutation_faults = check(root)
            if path == "src/batch.rs" and not any(
                "requires feature-gated forbid/deny with one SIMD exception" in fault
                for fault in mutation_faults
            ):
                return ["check_lints: SIMD self-test did not detect the second unsafe exception"]
            if not mutation_faults:
                return [f"check_lints: {path}: self-test accepted forbidden mutation"]
            target.write_text(original, encoding="utf-8")
    return []


def main() -> int:
    """Run standard checks and optional mutation tests."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    faults = self_test() if args.self_test else check(ROOT)
    for fault in faults:
        print(fault)
    if faults:
        return 1
    total = sum(
        int(line.split()[1])
        for line in (ROOT / "tools/lint/baseline.txt").read_text(encoding="utf-8").splitlines()
        if line.strip() and not line.lstrip().startswith("#")
    )
    print(f"lint standard v1: ok, {total} baseline exceptions")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
