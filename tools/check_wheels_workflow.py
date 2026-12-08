"""Gate check of .github/workflows/wheels.yml (standard library, plain text parse).

Checks: the tag trigger is py-v* only (no v* tag trigger) and workflow_dispatch is set; a job
publish needs the build job, runs only on py-v tags, uses environment pypi with the PyPI URL,
checks the version against the tag and the file names, and publishes with
pypa/gh-action-pypi-publish; id-token: write appears only in publish; every uses: line is
pinned to a 40-hex commit with a comment.

Usage: python3 -I tools/check_wheels_workflow.py [path]
       python3 -I tools/check_wheels_workflow.py --self-test
"""
import os
import re
import sys

WORKFLOW = ".github/workflows/wheels.yml"
PUBLISH_URL = "https://pypi.org/p/pyrmathroots"


def job_block(text, name):
    """Return the text of the top-level job `name` (two-space indent), or None."""
    lines = text.splitlines()
    start = None
    for i, line in enumerate(lines):
        if line == f"  {name}:":
            start = i
            break
    if start is None:
        return None
    end = len(lines)
    for j in range(start + 1, len(lines)):
        if re.match(r"^  \S", lines[j]):
            end = j
            break
    return "\n".join(lines[start:end])


def check(text):
    errors = []
    tags = re.findall(r"tags:\s*\[([^\]]*)\]", text)
    tag_values = []
    for group in tags:
        tag_values += [v.strip().strip("\"'") for v in group.split(",") if v.strip()]
    if tag_values != ["py-v*"]:
        errors.append(f"tag trigger must be exactly py-v*, found {tag_values}")
    if not re.search(r"^  workflow_dispatch:", text, re.M):
        errors.append("workflow_dispatch trigger is missing")

    publish = job_block(text, "publish")
    if publish is None:
        errors.append("job publish is missing")
    else:
        if not re.search(r"^    needs:\s*\[?\s*wheels\s*\]?\s*$", publish, re.M):
            errors.append("publish must need the build job wheels")
        if "startsWith(github.ref, 'refs/tags/py-v')" not in publish:
            errors.append("publish must run only when github.ref starts with refs/tags/py-v")
        if not re.search(r"^    runs-on:\s*ubuntu-24\.04\s*$", publish, re.M):
            errors.append("publish must run on ubuntu-24.04")
        if not re.search(r"^      name:\s*pypi\s*$", publish, re.M):
            errors.append("publish environment must be pypi")
        if f"url: {PUBLISH_URL}" not in publish:
            errors.append(f"publish environment url must be {PUBLISH_URL}")
        if "pyproject.toml" not in publish or "GITHUB_REF_NAME#py-v" not in publish:
            errors.append("publish must check the version in python/pyproject.toml against the tag")
        if "pyrmathroots-*" not in publish:
            errors.append("publish must check that every dist file starts with pyrmathroots-")
        if "pattern: wheels-*" not in publish or "merge-multiple: true" not in publish:
            errors.append("publish must download the wheels-* artifacts with merge-multiple")
        if not re.search(r"uses:\s*pypa/gh-action-pypi-publish@[0-9a-f]{40}\b", publish):
            errors.append("publish must use pypa/gh-action-pypi-publish")
        if not re.search(r"packages-dir:\s*dist\s*$", publish, re.M):
            errors.append("pypi publish must set packages-dir: dist")
        if not re.search(r"^      id-token: write\s*$", publish, re.M):
            errors.append("publish must have id-token: write")

    id_token_jobs = [m.start() for m in re.finditer(r"id-token:\s*write", text)]
    if len(id_token_jobs) != 1 or publish is None or "id-token: write" not in publish:
        errors.append("id-token: write must appear only in the publish job")

    for lineno, line in enumerate(text.splitlines(), 1):
        m = re.search(r"uses:\s*(\S+)", line)
        if not m:
            continue
        ref = m.group(1)
        pin = re.search(r"@([^\s#]+)", ref)
        if not pin or not re.fullmatch(r"[0-9a-f]{40}", pin.group(1)):
            errors.append(f"line {lineno}: uses: {ref} is not pinned to a 40-hex commit")
        if not re.search(r"#\s*\S", line):
            errors.append(f"line {lineno}: uses: line has no version comment")
    return errors


def self_test(good_text):
    """Given the real file passes, and each broken copy fails with a message."""
    assert check(good_text) == [], check(good_text)
    no_publish = good_text.split("\n  publish:")[0] + "\n"
    cases = {
        "without the publish job": no_publish,
        "unpinned action": good_text.replace(
            "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1",
            "actions/checkout@v7", 1),
        "v* tag trigger": good_text.replace('tags: ["py-v*"]', 'tags: ["v*"]', 1),
        "id-token in a build job": good_text.replace(
            "      contents: read\n    steps:\n      - uses: actions/checkout",
            "      contents: read\n      id-token: write\n    steps:\n      - uses: actions/checkout", 1),
        "wrong environment url": good_text.replace(PUBLISH_URL, "https://example.invalid/p/x", 1),
    }
    for label, text in cases.items():
        errors = check(text)
        if not errors:
            print(f"ERROR: self-test: {label} passed the check", file=sys.stderr)
            return 1
    print(f"wheels workflow check self-test: {len(cases)} broken copies rejected")
    return 0


def main(argv):
    here = os.path.dirname(os.path.abspath(__file__))
    root = os.path.dirname(here)
    if argv[1:] == ["--self-test"]:
        with open(os.path.join(root, WORKFLOW), encoding="utf-8") as fh:
            return self_test(fh.read())
    path = argv[1] if len(argv) > 1 else os.path.join(root, WORKFLOW)
    with open(path, encoding="utf-8") as fh:
        errors = check(fh.read())
    if errors:
        for error in errors:
            print(f"ERROR: wheels workflow: {error}", file=sys.stderr)
        return 1
    print("wheels workflow: py-v* trigger, publish job, pins and id-token scope OK")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
