"""Check that every public function in src/**/*.rs has its rustdoc sections.

Required: `# Usage`, `# Examples`, `# See also`, and `# Errors` when the function
returns a `Result`. Prints `file:line: name: missing ...` and exits 1 on any gap.
Standard library only. Usage: python3 -I tools/lint/check_fn_docs.py [root]
"""

import re
import sys
from pathlib import Path

FN_RE = re.compile(r"^\s*pub\s+(?:const\s+)?(?:unsafe\s+)?fn\s+(\w+)")
HEADING_RE = re.compile(r"^\s*///\s*#+\s*(.+?)\s*$")


def doc_block(lines: list[str], index: int) -> list[str]:
    """Return the `///` lines directly above lines[index], skipping attributes."""
    block = []
    i = index - 1
    while i >= 0:
        text = lines[i].strip()
        if text.startswith("#["):
            i -= 1
        elif text.endswith(")]") or text == "]":
            # End of a multi-line attribute: walk up to its `#[` line.
            while i >= 0 and not lines[i].strip().startswith("#["):
                i -= 1
            i -= 1
        elif text.startswith("///"):
            block.append(lines[i])
            i -= 1
        else:
            break
    return block


def signature(lines: list[str], index: int) -> str:
    """Return the signature text from the `fn` line up to the body or semicolon."""
    parts = []
    for line in lines[index:index + 40]:
        parts.append(line)
        if "{" in line or line.rstrip().endswith(";"):
            break
    return " ".join(parts)


def check_file(path: Path) -> list[str]:
    """Return one problem line per public function of `path` with missing sections."""
    problems = []
    lines = path.read_text(encoding="utf-8").splitlines()
    for index, line in enumerate(lines):
        match = FN_RE.match(line)
        if not match:
            continue
        headings = {m.group(1) for m in map(HEADING_RE.match, doc_block(lines, index)) if m}
        needed = ["Usage", "Examples", "See also"]
        sig = signature(lines, index)
        if "->" in sig and re.search(r"->\s*(?:[\w:]*::)?Result\b", sig):
            needed.append("Errors")
        missing = [name for name in needed if name not in headings]
        if missing:
            sections = ", ".join("# " + name for name in missing)
            problems.append(f"{path}:{index + 1}: {match.group(1)}: missing {sections}")
    return problems


def main(argv: list[str]) -> int:
    """Check every .rs file under the root and return the exit code."""
    root = Path(argv[1]) if len(argv) > 1 else Path("src")
    problems = []
    for path in sorted(root.rglob("*.rs")):
        problems.extend(check_file(path))
    for problem in problems:
        print(problem)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
