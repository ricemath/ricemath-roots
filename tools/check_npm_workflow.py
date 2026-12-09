#!/usr/bin/env python3
"""Check .github/workflows/npm.yml (standard library only).

Rules:
  1. The push trigger uses the tag pattern npm-v*.
  2. Every `npm publish` line without --dry-run sits in a job that has
     `if: github.ref_type == 'tag'` and `environment: npm`, so a manual run
     (workflow_dispatch) never publishes.
  3. The workflow checks that the tag is npm-v + the version in wasm/js/package.json.
  4. Every `uses:` line is pinned by a full 40-character commit sha.

Usage: check_npm_workflow.py FILE
       check_npm_workflow.py --self-test
"""
import re
import sys

SHA = re.compile(r"^[0-9a-f]{40}$")
USES = re.compile(r"^\s*-?\s*uses:\s*\S+@([^\s#]+)")
JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
PUBLISH = re.compile(r"\bnpm publish\b")


def check(text):
    """Return a list of (line number, message). An empty list means the file passes."""
    errors = []
    jobs = {}
    current = None
    in_jobs = False
    tag_pattern_ok = False
    publishes = []
    for number, line in enumerate(text.splitlines(), 1):
        if line.strip().startswith("#"):
            continue
        if not line.startswith(" ") and line.strip():
            in_jobs = line.startswith("jobs:")
            current = None
        if not in_jobs:
            if line.startswith("    tags:"):
                tag_pattern_ok = "'npm-v*'" in line or '"npm-v*"' in line or "npm-v*" in line
                if not tag_pattern_ok:
                    errors.append((number, "tag pattern is not npm-v*"))
            continue
        job = JOB.match(line)
        if job:
            current = job.group(1)
            jobs[current] = {"env": "", "if": ""}
            continue
        if current and line.startswith("    environment:"):
            jobs[current]["env"] = line.split(":", 1)[1].strip()
        if current and line.startswith("    if:"):
            jobs[current]["if"] = line.split(":", 1)[1].strip()
        if current and PUBLISH.search(line) and "--dry-run" not in line:
            publishes.append((number, current))
    if not tag_pattern_ok and not any(err[1] == "tag pattern is not npm-v*" for err in errors):
        errors.append((1, "tag pattern is not npm-v*: no npm-v* tag trigger found"))

    for number, job_name in publishes:
        info = jobs[job_name]
        if "github.ref_type == 'tag'" not in info["if"]:
            errors.append((number, "npm publish without --dry-run can run on workflow_dispatch: "
                                   "the job needs if: github.ref_type == 'tag'"))
        if info["env"] != "npm":
            errors.append((number, "the publish has no environment: npm"))

    if not re.search(r'expected="npm-v', text) or "package.json" not in text:
        errors.append((1, "tag/version check is missing: the tag must be npm-v + the version "
                          "in wasm/js/package.json"))

    for number, line in enumerate(text.splitlines(), 1):
        if line.strip().startswith("#"):
            continue
        use = USES.match(line)
        if use and not SHA.match(use.group(1)):
            errors.append((number, "action not pinned by a 40-character sha: " + use.group(1)))
    return errors


def self_test(good):
    if check(good):
        sys.exit(f"ERROR: self-test: the good workflow fails: {check(good)}")
    publish_dry = "        run: npm publish --dry-run --access public\n"
    unsafe = good.replace(publish_dry, "        run: npm publish --access public\n")
    cases = [
        ("publish without --dry-run on workflow_dispatch", unsafe,
         "can run on workflow_dispatch", "npm publish --access public"),
        ("publish job without environment npm", good.replace("    environment: npm\n", ""),
         "no environment: npm", "npm publish --provenance"),
        ("tag pattern not npm-v*", good.replace("tags: ['npm-v*']", "tags: ['v*']"),
         "tag pattern is not npm-v*", None),
        ("tag/version check missing", good.replace('expected="npm-v${version}"',
                                                   'expected="v${version}"'),
         "tag/version check is missing", None),
        ("action not pinned by sha", good.replace(
            "actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683", "actions/checkout@v4"),
         "not pinned by a 40-character sha", "uses: actions/checkout@v4"),
    ]
    for name, broken, want, marker in cases:
        found = check(broken)
        hits = [(n, msg) for n, msg in found if want in msg]
        if not hits:
            sys.exit(f"ERROR: self-test: '{name}' was not rejected: {found}")
        if marker:
            lines = broken.splitlines()
            where = [i for i, line in enumerate(lines, 1) if marker in line]
            if not any(n in where for n, _ in hits):
                sys.exit(f"ERROR: self-test: '{name}' names no line of the bad step: {hits}")
    print(f"npm workflow check self-test: {len(cases)} broken copies rejected")


def main(argv):
    if len(argv) == 2 and argv[1] == "--self-test":
        from pathlib import Path
        self_test(Path(".github/workflows/npm.yml").read_text(encoding="utf-8"))
        return 0
    if len(argv) != 2:
        print("usage: check_npm_workflow.py FILE | --self-test", file=sys.stderr)
        return 2
    path = argv[1]
    with open(path, encoding="utf-8") as handle:
        text = handle.read()
    errors = check(text)
    for number, message in errors:
        print(f"ERROR: {path}:{number}: {message}", file=sys.stderr)
    if errors:
        return 1
    print(f"npm workflow: tag npm-v* trigger, dry run on manual runs, environment npm, pins OK")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
