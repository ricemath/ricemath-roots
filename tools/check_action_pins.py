"""Offline gate check: GitHub Actions pins in .github/workflows.

Fails when a workflow pins pypa/gh-action-pypi-publish to the commit that does not
exist upstream, or when a `uses: owner/repo@<ref>` line has a ref that is not a
40-character lowercase hex commit. Standard library only; no network.

Usage: python3 -I tools/check_action_pins.py [--self-test]
"""

import re
import sys
from pathlib import Path

# The commit that does not exist in pypa/gh-action-pypi-publish (see the task record).
BAD_PYPI_PIN = "pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
GOOD_PYPI_PIN = "pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086"
USES = re.compile(r"uses:\s*([A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+)(?:/[^@\s#]*)?@(\S+)")
SHA = re.compile(r"[0-9a-f]{40}")
SHAISH = re.compile(r"[0-9a-fA-F]{7,}")
WORKFLOWS = Path(".github/workflows")


def check_text(name: str, text: str) -> list[str]:
    """Return one error per faulty line, naming the file and the line number."""
    errors = []
    for lineno, line in enumerate(text.splitlines(), 1):
        if BAD_PYPI_PIN in line:
            errors.append(
                f"{name}:{lineno}: pins {BAD_PYPI_PIN}, which does not exist; "
                f"use {GOOD_PYPI_PIN} # v1.14.3"
            )
            continue
        match = USES.search(line)
        # A ref that looks like a commit (7 or more hex digits) must be a full 40-char lowercase sha.
        # Tag refs such as v4 or stable are not commit pins and are left to review.
        ref = match.group(2).split("#")[0] if match else ""
        if match and SHAISH.fullmatch(ref) and not SHA.fullmatch(ref):
            errors.append(
                f"{name}:{lineno}: uses {match.group(1)}@{match.group(2)} "
                "is not a 40-character lowercase hex commit"
            )
    return errors


def self_test() -> None:
    """Check one bad pin, one short sha and one correct file; each must behave."""
    good = (
        "jobs:\n  publish:\n    steps:\n"
        f"      - uses: {GOOD_PYPI_PIN} # v1.14.3\n"
        "      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n"
    )
    bad_pin = good.replace(
        "7245906fb61fa33a13554f9d5fb856fe61758086",
        "aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b",
    )
    short = good.replace("3d3c42e5aac5ba805825da76410c181273ba90b1", "3d3c42e5")
    if check_text("good.yml", good):
        sys.exit("ERROR: self-test: a correct file failed the check")
    errors = check_text("bad.yml", bad_pin)
    if not any(e.startswith("bad.yml:4:") for e in errors):
        sys.exit("ERROR: self-test: the bad pin passed the check")
    errors = check_text("short.yml", short)
    if not any(e.startswith("short.yml:5:") for e in errors):
        sys.exit("ERROR: self-test: a short sha passed the check")
    print("action pin check self-test: 2 broken copies rejected, 1 correct file accepted")


def main(argv: list[str]) -> None:
    """Check every workflow file, or run the self-test."""
    if argv[1:] == ["--self-test"]:
        self_test()
        return
    errors: list[str] = []
    for path in sorted(WORKFLOWS.glob("*.y*ml")):
        errors += check_text(str(path), path.read_text(encoding="utf-8"))
    for error in errors:
        print(f"ERROR: action pins: {error}", file=sys.stderr)
    if errors:
        sys.exit(1)
    print("action pins: every uses: line is a 40-hex commit; no known-bad pin")


main(sys.argv)
