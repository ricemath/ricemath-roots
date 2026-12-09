"""Check .github/workflows/npm.yml (standard library only).

Rules: tag trigger npm-v*; a real `npm publish` sits in a job with
`if: github.ref_type == 'tag'` and `environment: npm`; the tag check against
wasm/js/package.json exists; every `uses:` is pinned by a 40-character sha.
Usage: check_npm_workflow.py FILE | --self-test
"""

import re
import sys
from pathlib import Path

SHA = re.compile(r"[0-9a-f]{40}")
USES = re.compile(r"^\s*-?\s*uses:\s*\S+@(\S+)")
JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
PUBLISH = re.compile(r"\bnpm publish\b")


Jobs = dict[str, dict[str, str]]


def _scan(text: str) -> tuple[Jobs, list[tuple[int, str]], tuple[int, str] | None]:
    """Return (jobs, publish lines, tags line) of the workflow text."""
    jobs: Jobs = {}
    publishes: list[tuple[int, str]] = []
    tags = None
    current = None
    in_jobs = False
    for number, line in enumerate(text.splitlines(), 1):
        if line.strip().startswith("#"):
            continue
        if line.strip().startswith("tags:"):
            tags = (number, line)
        if line.strip() and not line.startswith(" "):
            in_jobs = line.startswith("jobs:")
            current = None
        job = JOB.match(line) if in_jobs else None
        if job:
            current = job.group(1)
            jobs[current] = {"if": "", "environment": ""}
        elif current is not None:
            _job_line(line, number, current, jobs, publishes)
    return jobs, publishes, tags


def _job_line(line: str, number: int, current: str, jobs: Jobs,
              publishes: list[tuple[int, str]]) -> None:
    """Record one job line: its if, its environment or a real publish."""
    for key in ("if", "environment"):
        if line.startswith(f"    {key}:"):
            jobs[current][key] = line.split(":", 1)[1].strip()
    if PUBLISH.search(line) and "--dry-run" not in line:
        publishes.append((number, current))


def _pin_errors(text: str) -> list[tuple[int, str]]:
    """Return (line number, message) for each uses: line not pinned by a 40-character sha."""
    errors: list[tuple[int, str]] = []
    for number, line in enumerate(text.splitlines(), 1):
        use = USES.match(line)
        if use and not SHA.fullmatch(use.group(1)):
            errors.append((number, f"action not pinned by a 40-character sha: {use.group(1)}"))
    return errors


def check(text: str) -> list[tuple[int, str]]:
    """Return (line number, message) for each rule the text breaks."""
    errors: list[tuple[int, str]] = _pin_errors(text)
    jobs, publishes, tags = _scan(text)
    if tags is None:
        errors.append((1, "tag pattern is not npm-v*: no tags trigger found"))
    elif "npm-v*" not in tags[1]:
        errors.append((tags[0], "tag pattern is not npm-v*"))
    if 'expected="npm-v' not in text or "wasm/js/package.json" not in text:
        errors.append((1, "tag/version check is missing: tag must be npm-v + package.json version"))
    for number, name in publishes:
        info = jobs[name]
        if "github.ref_type == 'tag'" not in info["if"]:
            errors.append((number, (
                "npm publish without --dry-run can run on workflow_dispatch: "
                "the job needs if: github.ref_type == 'tag'")))
        if info["environment"] != "npm":
            errors.append((number, "the publish has no environment: npm"))
    return errors


GOOD = """on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
jobs:
  build:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Tag check
        if: github.ref_type == 'tag'
        run: |
          version=$(node -p "require('./wasm/js/package.json').version")
          expected="npm-v${version}"
      - name: Dry run
        if: github.event_name == 'workflow_dispatch'
        run: npm publish --dry-run --access public
  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-latest
    environment: npm
    steps:
      - run: npm publish --provenance --access public
"""

PUBLISH_IF = "    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n"

MUTANTS = {
    "publish job without if (runs on workflow_dispatch)": GOOD.replace(PUBLISH_IF, ""),
    "publish without environment npm": GOOD.replace("    environment: npm\n", ""),
    "tag pattern not npm-v*": GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"),
    "tag/version check missing": GOOD.replace(
        'expected="npm-v${version}"', 'expected="${version}"'),
    "action not pinned by sha": GOOD.replace("11bd71901bbe5b1630ceea73d27597364c9af683", "v4"),
}


def main(argv: list[str]) -> None:
    """Self-test the rules, or check the workflow file named on the command line."""
    if argv[1:] == ["--self-test"]:
        if check(GOOD):
            sys.exit("ERROR: self-test: a correct file failed the check")
        for label, text in MUTANTS.items():
            if not check(text):
                sys.exit(f"ERROR: self-test: {label} passed the check")
        print(f"npm workflow check self-test: {len(MUTANTS)} broken copies rejected, "
              "1 good file accepted")
        return
    if len(argv) != 2:
        sys.exit("usage: check_npm_workflow.py FILE | --self-test")
    path = argv[1]
    errors = check(Path(path).read_text(encoding="utf-8"))
    for number, message in errors:
        print(f"ERROR: {path}:{number}: {message}", file=sys.stderr)
    if errors:
        sys.exit(1)
    print(f"npm workflow: {path} OK (tag npm-v*, dry run on manual runs, "
          "environment npm, pins)")


main(sys.argv)
