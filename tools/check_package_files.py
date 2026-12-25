"""Check that each named [[bench]], [[test]] and [[example]] of Cargo.toml is in the crates.io package.

Standard library only (tomllib). Usage:
    python3 -I tools/check_package_files.py PACKED_LIST
    python3 -I tools/check_package_files.py --self-test PACKED_LIST

PACKED_LIST is the output of `cargo package --list --allow-dirty --offline`, one path per line.
The self-test takes the benches/ files out of a copy of that list and requires a failure.
"""

import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
# Manifest table name -> default folder of the target's file (Cargo autodiscovery).
KINDS = {"bench": "benches", "test": "tests", "example": "examples"}


def target_files(manifest: dict) -> list[tuple[str, list[str]]]:
    """Return (label, candidate paths) for each named bench, test and example entry."""
    found = []
    for kind, folder in KINDS.items():
        for entry in manifest.get(kind, []):
            name = entry.get("name")
            if not name:
                continue
            if "path" in entry:
                candidates = [entry["path"]]
            else:
                candidates = [f"{folder}/{name}.rs", f"{folder}/{name}/main.rs"]
            found.append((f"[[{kind}]] {name}", candidates))
    return found


def packed_set(text: str) -> set[str]:
    """Return the non-empty paths of a `cargo package --list` output."""
    return {line.strip() for line in text.splitlines() if line.strip()}


def problems(manifest_text: str, packed: set[str]) -> list[str]:
    """Return one message per target whose file is not in the packed list."""
    result = []
    for label, candidates in target_files(tomllib.loads(manifest_text)):
        if not any(candidate in packed for candidate in candidates):
            result.append(f"{label}: none of {', '.join(candidates)} is in the package")
    return result


def self_test(packed_text: str) -> int:
    """Prove the check passes on the real list and fails without the benches/ files."""
    manifest_text = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    packed = packed_set(packed_text)
    if problems(manifest_text, packed):
        print("self-test: the real package list already fails", file=sys.stderr)
        return 1
    without_benches = {path for path in packed if not path.startswith("benches/")}
    if len(without_benches) == len(packed):
        print("self-test: the package list has no benches/ file to remove", file=sys.stderr)
        return 1
    if not problems(manifest_text, without_benches):
        print("self-test: a list without benches/ passed the check", file=sys.stderr)
        return 1
    print("self-test: package file check passes and fails without benches/")
    return 0


def main(argv: list[str]) -> int:
    """Run the check, or its self-test, and return the exit status."""
    if len(argv) == 3 and argv[1] == "--self-test":
        return self_test(argv[2])
    if len(argv) != 2:
        print(__doc__, file=sys.stderr)
        return 2
    manifest_text = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    failed = problems(manifest_text, packed_set(argv[1]))
    for message in failed:
        print(f"ERROR: crates.io package: {message}", file=sys.stderr)
    if failed:
        return 1
    print("crates.io package: every named bench, test and example is packed")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
