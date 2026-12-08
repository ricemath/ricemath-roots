"""Gate check of .github/workflows/wheels.yml (standard library, plain text parse).

Checks: the tag trigger is py-v* only (no v* tag trigger) and workflow_dispatch is set; the job
publish needs the build job, runs only on py-v tags, uses environment pypi with the PyPI URL,
checks the version against the tag and the file names, and publishes with
pypa/gh-action-pypi-publish; id-token: write appears only in publish; every uses: line is
pinned to a 40-hex commit with a comment.

Usage: python3 -I tools/check_wheels_workflow.py [path]
       python3 -I tools/check_wheels_workflow.py --self-test
"""

import re
import sys
from pathlib import Path

WORKFLOW = Path(".github/workflows/wheels.yml")
PUBLISH_URL = "https://pypi.org/p/pyrmathroots"
MULTILINE = re.MULTILINE


def job_block(text: str, name: str) -> str | None:
    """Return the text of the top-level job `name` (two-space indent), or None."""
    lines = text.splitlines()
    start = next((i for i, line in enumerate(lines) if line == f"  {name}:"), None)
    if start is None:
        return None
    end = next((j for j in range(start + 1, len(lines)) if re.match(r"^  \S", lines[j])),
               len(lines))
    return "\n".join(lines[start:end])


def trigger_errors(text: str) -> list[str]:
    """Check the on: block: py-v* tag only, and workflow_dispatch."""
    errors = []
    tag_values = []
    for group in re.findall(r"tags:\s*\[([^\]]*)\]", text):
        tag_values += [v.strip().strip("\"'") for v in group.split(",") if v.strip()]
    if tag_values != ["py-v*"]:
        errors.append(f"tag trigger must be exactly py-v*, found {tag_values}")
    if not re.search(r"^  workflow_dispatch:", text, MULTILINE):
        errors.append("workflow_dispatch trigger is missing")
    return errors


def publish_errors(publish: str) -> list[str]:
    """Check the publish job block."""
    checks = [
        (r"^    needs:\s*\[?\s*wheels\s*\]?\s*$", "publish must need the build job wheels"),
        (r"^    runs-on:\s*ubuntu-24\.04\s*$", "publish must run on ubuntu-24.04"),
        (r"^      name:\s*pypi\s*$", "publish environment must be pypi"),
        (r"^      id-token: write\s*$", "publish must have id-token: write"),
        (r"^\s*packages-dir:\s*dist\s*$", "pypi publish must set packages-dir: dist"),
        (r"uses:\s*pypa/gh-action-pypi-publish@[0-9a-f]{40}\b",
         "publish must use pypa/gh-action-pypi-publish"),
    ]
    errors = [message for pattern, message in checks if not re.search(pattern, publish, MULTILINE)]
    literals = [
        ("startsWith(github.ref, 'refs/tags/py-v')",
         "publish must run only when github.ref starts with refs/tags/py-v"),
        (f"url: {PUBLISH_URL}", f"publish environment url must be {PUBLISH_URL}"),
        ("pyproject.toml", "publish must check python/pyproject.toml against the tag"),
        ("GITHUB_REF_NAME#py-v", "publish must compare the version with the tag"),
        ("pyrmathroots-*", "publish must check that dist files start with pyrmathroots-"),
        ("pattern: wheels-*", "publish must download the wheels-* artifacts"),
        ("merge-multiple: true", "publish must merge the wheels-* artifacts"),
    ]
    errors += [message for literal, message in literals if literal not in publish]
    return errors


def check(text: str) -> list[str]:
    """Return every fault of the workflow text; an empty list means it passes."""
    errors = trigger_errors(text)
    publish = job_block(text, "publish")
    if publish is None:
        errors.append("job publish is missing")
    else:
        errors += publish_errors(publish)
    id_token_count = len(re.findall(r"id-token:\s*write", text))
    if id_token_count != 1 or publish is None or "id-token: write" not in publish:
        errors.append("id-token: write must appear only in the publish job")
    for lineno, line in enumerate(text.splitlines(), 1):
        match = re.search(r"uses:\s*(\S+)", line)
        if not match:
            continue
        pin = re.search(r"@([^\s#]+)", match.group(1))
        if not pin or not re.fullmatch(r"[0-9a-f]{40}", pin.group(1)):
            errors.append(f"line {lineno}: uses: {match.group(1)} is not pinned to a 40-hex commit")
        if not re.search(r"#\s*\S", line):
            errors.append(f"line {lineno}: uses: line has no version comment")
    return errors


def self_test(good: str) -> int:
    """Given the real file passes, and each broken copy fails."""
    if check(good):
        print(f"ERROR: self-test: the real workflow fails: {check(good)}", file=sys.stderr)
        return 1
    cases = {
        "without the publish job": good.split("\n  publish:")[0] + "\n",
        "unpinned action": good.replace(
            "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1",
            "actions/checkout@v7", 1),
        "v* tag trigger": good.replace('tags: ["py-v*"]', 'tags: ["v*"]', 1),
        "id-token in a build job": good.replace(
            "      contents: read\n    steps:\n      - uses: actions/checkout",
            "      contents: read\n      id-token: write\n    steps:\n      - uses: actions/checkout",
            1),
        "wrong environment url": good.replace(PUBLISH_URL, "https://example.invalid/p/x", 1),
    }
    for label, text in cases.items():
        if not check(text):
            print(f"ERROR: self-test: {label} passed the check", file=sys.stderr)
            return 1
    print(f"wheels workflow check self-test: {len(cases)} broken copies rejected")
    return 0


def main(argv: list[str]) -> int:
    """Check the workflow file, or run the self-test."""
    root = Path(__file__).resolve().parent.parent
    if argv[1:] == ["--self-test"]:
        return self_test((root / WORKFLOW).read_text(encoding="utf-8"))
    path = Path(argv[1]) if len(argv) > 1 else root / WORKFLOW
    errors = check(path.read_text(encoding="utf-8"))
    for error in errors:
        print(f"ERROR: wheels workflow: {error}", file=sys.stderr)
    if errors:
        return 1
    print("wheels workflow: py-v* trigger, publish job, pins and id-token scope OK")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
