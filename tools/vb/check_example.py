"""Check the example of vb/README.md against the program and its output.

Standard library only. The code block must equal the program; the output block must equal
the output of that program.
Usage: python3 -I tools/vb/check_example.py <page> <program.vb> <output file>
"""

import re
import sys
from pathlib import Path


def main(argv: list[str]) -> None:
    """Compare the page with the program and its output."""
    page = Path(argv[1]).read_text(encoding="utf-8")
    code = re.search(r"```vb\n(.*?)```", page, re.DOTALL)
    out = re.search(r"\nOutput:\n\n```text\n(.*?)```", page, re.DOTALL)
    if not code or not out:
        sys.exit("ERROR: vb page: no example code block or no Output block")
    program = Path(argv[2]).read_text(encoding="utf-8")
    if code.group(1).strip() != program.strip():
        sys.exit("ERROR: vb page: the example code differs from vb/net/example/Program.vb")
    if out.group(1).strip() != Path(argv[3]).read_text(encoding="utf-8").strip():
        sys.exit("ERROR: vb page: the output of the example differs from the page")
    print("vb page: example code and output equal the page")


main(sys.argv)
