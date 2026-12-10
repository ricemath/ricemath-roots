"""Offline gate check: dtolnay/rust-toolchain steps name their toolchain.

With a commit id as the reference, the action declares the input `toolchain` as required
and has no default, so every step that pins `dtolnay/rust-toolchain@<40 hex>` must give
a `with:` block that sets `toolchain`. Standard library only; no network.

Usage: python3 -I tools/check_toolchain_input.py [--self-test]
"""

import re
import sys
from pathlib import Path

ACTION = "dtolnay/rust-toolchain"
USES = re.compile(r"^\s*-?\s*uses:\s*" + re.escape(ACTION) + r"@([0-9a-f]{40})\b")
WORKFLOWS = Path(".github/workflows")


def check_text(name: str, text: str) -> list[str]:
    """Return one error per dtolnay/rust-toolchain@<commit> step that lacks a toolchain input."""
    errors = []
    lines = text.splitlines()
    for index, line in enumerate(lines):
        if not USES.search(line):
            continue
        step_indent = len(line) - len(line.lstrip())
        # The step's own keys follow the uses line, until the next list item or dedent.
        has_toolchain = False
        for later in lines[index + 1:]:
            stripped = later.strip()
            if not stripped:
                continue
            indent = len(later) - len(later.lstrip())
            if indent <= step_indent:
                break
            if re.match(r"toolchain:\s*\S", stripped):
                has_toolchain = True
        if not has_toolchain:
            errors.append(
                f"{name}:{index + 1}: uses {ACTION}@<commit id> without a `with:` "
                "block that sets `toolchain`"
            )
    return errors


def self_test() -> None:
    """Run the self-test: a step without a toolchain must fail; a step with one must pass."""
    sha = "e97e2d8cc328f1b50210efc529dca0028893a2d9"
    missing = (
        "jobs:\n  build:\n    steps:\n"
        f"      - uses: {ACTION}@{sha} # stable\n"
        "      - name: Build\n        run: cargo build\n"
    )
    good = (
        "jobs:\n  build:\n    steps:\n"
        f"      - uses: {ACTION}@{sha} # stable\n"
        "        with:\n          toolchain: stable\n"
        "      - name: Build\n        run: cargo build\n"
    )
    if not check_text("missing.yml", missing):
        sys.exit("ERROR: self-test: a step without a toolchain input passed the check")
    if check_text("good.yml", good):
        sys.exit("ERROR: self-test: a step with a toolchain input failed the check")
    print("toolchain input self-test: 1 broken copy rejected, 1 correct copy accepted")


def main(argv: list[str]) -> None:
    """Check every workflow file, or run the self-test."""
    if argv[1:] == ["--self-test"]:
        self_test()
        return
    errors: list[str] = []
    for path in sorted(WORKFLOWS.glob("*.y*ml")):
        errors += check_text(str(path), path.read_text(encoding="utf-8"))
    for error in errors:
        print(f"ERROR: rust toolchain input: {error}", file=sys.stderr)
    if errors:
        sys.exit(1)
    print("rust toolchain input: every dtolnay/rust-toolchain commit pin names its toolchain")


main(sys.argv)
