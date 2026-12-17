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
    lib = Path("target/release/libricemath_roots_capi.a").resolve()
    pairs = example_pairs(page)
    if len(pairs) < 10:
        print(f"check_c_examples: only {len(pairs)} example pairs found")
        return 1
    bad = 0
    with tempfile.TemporaryDirectory() as tmp:
        # The commands run in tmp on fixed names, so each argument list is a literal.
        (Path(tmp) / "include").symlink_to(Path("capi/include").resolve())
        (Path(tmp) / "lib.a").symlink_to(lib)
        for n, (code, expected) in enumerate(pairs, 1):
            (Path(tmp) / "e.c").write_text(code, encoding="utf-8")
            built = subprocess.run(
                ["/usr/bin/env", "cc", "-std=c99", "-Wall", "-Wextra", "-I", "include", "e.c",
                 "lib.a", "-ldl", "-lpthread", "-lm", "-o", "e"],
                cwd=tmp, capture_output=True, text=True, check=False,
            )
            if built.returncode != 0:
                print(f"example {n}: build failed\n{built.stderr}")
                bad += 1
                continue
            run = subprocess.run(["./e"], cwd=tmp, capture_output=True, text=True, check=False)
            out = run.stdout
            if out != expected:
                print(f"example {n}: output differs\n--- page\n{expected}--- actual\n{out}")
                bad += 1
    print(f"C page examples: {len(pairs) - bad} of {len(pairs)} match")
    return 1 if bad else 0


sys.exit(main())
