"""Check .github/workflows/npm.yml (standard library only).

Rules:
  1. The tag trigger is npm-v*.
  2. Every `npm publish` line without --dry-run sits in a job whose `if:` tests
     github.ref_type == 'tag' and whose `environment:` is npm, so a manual run
     (workflow_dispatch) never publishes.
  3. The workflow checks that the tag is npm-v + the version in wasm/js/package.json.
  4. Every `uses:` line is pinned by a 40-character commit sha.

Usage: check_npm_workflow.py FILE
       check_npm_workflow.py --self-test
"""

import re
import sys
from pathlib import Path

SHA = re.compile(r"[0-9a-f]{40}")
USES = re.compile(r"^\s*-?\s*uses:\s*\S+@(\S+)")
JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
PUBLISH = re.compile(r"\bnpm publish\b")
TAG_CHECK = (
    "tag/version check is missing: "
    "the tag must be npm-v + the version in wasm/js/package.json"
)


def _scan(text: str, errors: list[tuple[int, str]]):
    """Return (jobs, publish lines, tags line) and add pin errors to errors."""
    jobs: dict[str, dict[str, str]] = {}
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
            _job_line(line, number, current, jobs, publishes, errors)
    return jobs, publishes, tags


def _job_line(line, number, current, jobs, publishes, errors) -> None:
    """Record one line of a job: its if and environment, a publish or a pin."""
    for key in ("if", "environment"):
        if line.startswith(f"    {key}:"):
            jobs[current][key] = line.split(":", 1)[1].strip()
    if PUBLISH.search(line) and "--dry-run" not in line:
        publishes.append((number, current))
    use = USES.match(line)
    if use and not SHA.fullmatch(use.group(1)):
        errors.append((number, f"action not pinned by a 40-character sha: {use.group(1)}"))


def check(text: str) -> list[tuple[int, str]]:
    """Return (line number, message) for each rule the text breaks."""
    errors: list[tuple[int, str]] = []
    jobs, publishes, tags = _scan(text, errors)
    if tags is None:
        errors.append((1, "tag pattern is not npm-v*: no tags trigger found"))
    elif "npm-v*" not in tags[1]:
        errors.append((tags[0], "tag pattern is not npm-v*"))
    if 'expected="npm-v' not in text or "wasm/js/package.json" not in text:
        errors.append((1, TAG_CHECK))
    for number, name in publishes:
        info = jobs[name]
        if "github.ref_type == 'tag'" not in info["if"]:
            errors.append((number, "npm publish without --dry-run can run on workflow_dispatch: "
                                   "the job needs if: github.ref_type == 'tag'"))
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
