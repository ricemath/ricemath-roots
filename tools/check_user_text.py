"""Check the text that a user reads: no names of tasks, plan rows or private files.

The pages copy the citations of spec/ and the doc comments of src/, so those are checked too.
Not checked: cobol/, code blocks, PROVENANCE.md, PLAN.md, docs/planning/, docs/expansion/,
docs/sources/. Standard library only. Usage: python3 -I tools/check_user_text.py [--self-test]
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Each rule: (name, compiled pattern). A line that matches a pattern is a fault.
RULES = [
    ("plan row", re.compile(r"\bplan rows?\b", re.IGNORECASE)),
    ("task name", re.compile(r"\bROOTS(?:-[A-Z0-9]+){2,}\b")),
    ("Row or task before a task name", re.compile(r"\b(?:Row|task) `?ROOTS-[A-Z0-9-]*")),
]

# Work notes in docs/ that no page links to. Each has a reason; a note here is not checked.
WORK_NOTES: dict[str, str] = {}

# Citation fields of spec/*.yaml. The key `row:` is not here: no page shows it.
CITATION_KEY = re.compile(r"^\s*(?:-\s*)?(source|via|read|locator|note):\s*(.*)$")


def code_free_lines(lines: list[str]) -> list[tuple[int, str]]:
    """Return (line number, text) of the lines outside fenced code blocks."""
    out = []
    fenced = False
    for n, line in enumerate(lines, 1):
        if line.lstrip().startswith("```"):
            fenced = not fenced
            continue
        if not fenced:
            out.append((n, line))
    return out


def faults_in(label: str, numbered: list[tuple[int, str]]) -> list[str]:
    """Return one fault line for each text line that breaks a rule."""
    faults = []
    for n, line in numbered:
        for name, pattern in RULES:
            if pattern.search(line):
                faults.append(f"{label}:{n}: {name}: {line.strip()}")
    return faults


def md_files() -> list[Path]:
    """Return the Markdown files that users read."""
    files = [ROOT / "README.md", ROOT / "CHANGELOG.md"]
    files += sorted(ROOT.glob("*/README.md"))
    files += sorted((ROOT / "docs").glob("*.md"))
    for sub in ("docs/pages", "docs/guide", "docs/validation"):
        files += sorted((ROOT / sub).rglob("*.md"))
    skip = {ROOT / name for name in WORK_NOTES} | {ROOT / "cobol" / "README.md"}
    return [f for f in dict.fromkeys(files) if f.is_file() and f not in skip]


def check_repo() -> list[str]:
    """Check the repository; return the faults."""
    faults = []
    for path in md_files():
        lines = path.read_text(encoding="utf-8").splitlines()
        faults += faults_in(path.relative_to(ROOT).as_posix(), code_free_lines(lines))
    for path in sorted((ROOT / "spec").rglob("*.yaml")):
        lines = path.read_text(encoding="utf-8").splitlines()
        cited = [(n, m.group(2)) for n, line in enumerate(lines, 1)
                 if (m := CITATION_KEY.match(line))]
        faults += faults_in(path.relative_to(ROOT).as_posix(), cited)
    for path in sorted((ROOT / "src").rglob("*.rs")):
        lines = path.read_text(encoding="utf-8").splitlines()
        docs = [(n, line) for n, line in enumerate(lines, 1)
                if line.lstrip().startswith(("//!", "///"))]
        faults += faults_in(path.relative_to(ROOT).as_posix(), docs)
    return faults


def expect(ok: object, what: str) -> None:
    """Stop the self-test with a message when a case is wrong."""
    if not ok:
        sys.exit(f"ERROR: check_user_text self-test: {what}")


def self_test() -> None:
    """Each bad case must fail; a COBOL name and a code block must pass."""
    plan = faults_in("p.md", [(1, "Each plan row keeps its text.")])
    expect(len(plan) == 1 and "plan row" in plan[0], "plan row must fail")
    plural = faults_in("p.md", [(1, "Two plan rows.")])
    expect(len(plural) == 1, "plan rows must fail")
    task = faults_in("p.md", [(3, "See ROOTS-BRENT-SOLVER for this.")])
    expect(len(task) == 1 and ":3:" in task[0], "task name must fail with its line")
    named = faults_in("p.md", [(1, "Row `ROOTS-ITP-SOLVER`; tests in x.rs")])
    expect(len(named) >= 1, "Row before a task name must fail")
    tasked = faults_in("p.md", [(1, "by task ROOTS-SYSTEMS-OF-EQUATIONS-RS here")])
    expect(len(tasked) >= 1, "task before a task name must fail")
    cobol = faults_in("c.cbl", [(1, "       MOVE RM-LOAN-OK TO WS-FLAG.")])
    expect(cobol == [], "COBOL name must pass")
    fenced = code_free_lines(["text", "```", "plan row", "```", "more"])
    expect([n for n, _ in fenced] == [1, 5], "code block must be skipped")
    expect(faults_in("p.md", [(1, "The plan is clear.")]) == [], "plain word plan must pass")
    print("check_user_text self-test: 6 fault cases found, 2 correct cases accepted")


def main(argv: list[str]) -> None:
    """Check the user text, or run the self-test."""
    if argv[1:] == ["--self-test"]:
        self_test()
        return
    faults = check_repo()
    for f in faults:
        print(f"ERROR: user text: {f}", file=sys.stderr)
    if faults:
        sys.exit(1)
    print("user text: ok")


if __name__ == "__main__":
    main(sys.argv)
