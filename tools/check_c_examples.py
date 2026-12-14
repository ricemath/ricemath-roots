"""Run every C example block of docs/c-api.md and compare its output with the block after it.

Standard library only. Usage: python3 -I tools/check_c_examples.py
Needs target/release/libricemath_roots_capi.a (the gate builds it) and a C compiler.
"""

import re
import subprocess
import sys
import tempfile
from pathlib import Path

FENCE = re.compile(r"^```(\w*)\n(.*?)^```$", re.DOTALL | re.MULTILINE)


def example_pairs(page: str) -> list[tuple[str, str]]:
    """Return (c code, printed text) for each c block that the next block of type text follows."""
    blocks = FENCE.findall(page)
    return [
        (blocks[i][1], blocks[i + 1][1])
        for i in range(len(blocks) - 1)
        if blocks[i][0] == "c" and blocks[i + 1][0] == "text"
    ]


def main() -> int:
    """Build and run each C page example; return 1 on any mismatch."""
    page = Path("docs/c-api.md").read_text(encoding="utf-8")
    lib = "target/release/libricemath_roots_capi.a"
    pairs = example_pairs(page)
    if len(pairs) < 10:
        print(f"check_c_examples: only {len(pairs)} example pairs found")
        return 1
    bad = 0
    with tempfile.TemporaryDirectory() as tmp:
        for n, (code, expected) in enumerate(pairs, 1):
            src, exe = Path(tmp) / f"e{n}.c", Path(tmp) / f"e{n}"
            src.write_text(code, encoding="utf-8")
            cc = ["cc", "-std=c99", "-Wall", "-Wextra", "-I", "capi/include", str(src), lib,
                  "-ldl", "-lpthread", "-lm", "-o", str(exe)]
            built = subprocess.run(cc, capture_output=True, text=True, check=False)  # noqa: S603
            if built.returncode != 0:
                print(f"example {n}: build failed\n{built.stderr}")
                bad += 1
                continue
            run = subprocess.run([str(exe)], capture_output=True, text=True, check=False)  # noqa: S603
            out = run.stdout
            if out != expected:
                print(f"example {n}: output differs\n--- page\n{expected}--- actual\n{out}")
                bad += 1
    print(f"C page examples: {len(pairs) - bad} of {len(pairs)} match")
    return 1 if bad else 0


sys.exit(main())
