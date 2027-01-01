"""Check maven.yml text: jar library feature-free, catalog library in replay, no $PWD."""

import re
import sys
from pathlib import Path


def problems(text: str) -> list[str]:
    """Return the faults found in the text of maven.yml."""
    errors = [
        f"line {number}: library of the jar is built with --features"
        for number, line in enumerate(text.splitlines(), 1)
        if "cargo build" in line and "$LIB_CAPI_PACKAGE" in line and "--features" in line
        and "--target-dir target/java/catalog" not in line
    ]
    if "--features catalog --target-dir target/java/catalog" not in text:
        errors.append("job replay does not build the catalog library")
    if "-Dricemath.roots.catalog=" not in text:
        errors.append("job replay does not give the catalog library path to the test")
    start = text.find("Run the Java replay")
    end = text.find("\n  publish:", start)
    step = text[start:end] if start >= 0 else ""
    if not step:
        errors.append("replay step not found")
    for number, line in enumerate(step.splitlines(), 1):
        if "$PWD" in line and re.search(r"(-cp|-D|jarpath=)", line):
            errors.append(f"replay step line {number}: $PWD in a class path or option")
    return errors


def main() -> None:
    """Run the check, or its self-test with --self-test."""
    text = Path(".github/workflows/maven.yml").read_text(encoding="utf-8")
    if "--self-test" in sys.argv:
        bad = [
            text.replace("jarpath=$(ls jarfile/", 'jarpath=$(ls "$PWD"/jarfile/'),
            text.replace(
                '-Dricemath.roots.catalog="target', '-Dricemath.roots.catalog="$PWD/target'
            ),
            text.replace('--target "$TARGET" -p "$LIB_CAPI_PACKAGE"',
                         '--target "$TARGET" -p "$LIB_CAPI_PACKAGE" --features catalog'),
            text.replace(
                "--features catalog --target-dir target/java/catalog",
                "--target-dir target/java/catalog",
            ),
            text.replace("-Dricemath.roots.catalog=", "-Dother="),
        ]
        for n, copy in enumerate(bad):
            if copy == text or not problems(copy):
                sys.exit(f"self-test {n}: incorrect copy was not found")
        print("maven.yml check self-test OK")
        return
    errors = problems(text)
    for error in errors:
        print("ERROR: maven.yml:", error, file=sys.stderr)
    if errors:
        sys.exit(1)
    print("maven.yml replay text OK")


main()
