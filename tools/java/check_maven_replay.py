"""Check the text of maven.yml: jar library has no feature, replay has a catalog library, no $PWD in class paths."""

import re
import sys
from pathlib import Path


def problems(text):
    errors = []
    for number, line in enumerate(text.splitlines(), 1):
        if "cargo build" in line and "$LIB_CAPI_PACKAGE" in line and "--features" in line \
                and "--target-dir target/java/catalog" not in line:
            errors.append(f"line {number}: library of the jar is built with --features")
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


def main():
    text = Path(".github/workflows/maven.yml").read_text(encoding="utf-8")
    if "--self-test" in sys.argv:
        bad = [
            text.replace("jarpath=$(ls jarfile/", 'jarpath=$(ls "$PWD"/jarfile/'),
            text.replace('-Dricemath.roots.catalog="target', '-Dricemath.roots.catalog="$PWD/target'),
            text.replace('--target "$TARGET" -p "$LIB_CAPI_PACKAGE"',
                         '--target "$TARGET" -p "$LIB_CAPI_PACKAGE" --features catalog'),
            text.replace("--features catalog --target-dir target/java/catalog", "--target-dir target/java/catalog"),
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
