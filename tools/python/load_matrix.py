#!/usr/bin/env python3
"""Load pyrmathroots with its ctypes layer on each Python 3.11 to 3.14 found on this box, and solve.

Usage: python3 -I tools/python/load_matrix.py <libricemath_roots_capi.so> <python-source-dir>

Interpreters are looked up as `python3.N` on PATH and as `python3.N` under
~/.local/share/uv/python/cpython-3.N*/bin/. A missing version is printed as not found and is no error.
At least one version below 3.14 must run when one is on the box; otherwise the check fails.
The solve is one equation, x^3 - 2x - 5 = 0 on [2, 3], through the ctypes backend.
"""

import glob
import os
import shutil
import subprocess
import sys
from pathlib import Path

VERSIONS = (11, 12, 13, 14)
CHILD = r"""
import sys
sys.path.insert(0, sys.argv[1])
import pyrmathroots
assert pyrmathroots.BACKEND == "ctypes", pyrmathroots.BACKEND
from pyrmathroots import bisect
root = bisect(lambda x: x * x * x - 2 * x - 5, 2.0, 3.0).root
assert abs(root - 2.0945514815423265) < 1e-9, root
print(f"{sys.version_info.major}.{sys.version_info.minor} solved x={root:.10f}")
"""


def candidates(minor: int) -> list[str]:
    """Interpreter paths for Python 3.<minor> that exist on this box, first match first."""
    found: list[str] = []
    on_path = shutil.which(f"python3.{minor}")
    if on_path:
        found.append(on_path)
    pattern = os.path.expanduser(f"~/.local/share/uv/python/cpython-3.{minor}*/bin/python3.{minor}")
    found += sorted(p for p in glob.glob(pattern) if os.access(p, os.X_OK))
    return found


def run(python: str, lib: str, source: str) -> tuple[bool, str]:
    """Run the load and the solve in one interpreter; return success and its output."""
    env = {
        "PATH": os.environ.get("PATH", ""),
        "PYRMATHROOTS_BACKEND": "ctypes",
        "RICEMATH_ROOTS_LIB": lib,
        "PYTHONDONTWRITEBYTECODE": "1",
    }
    done = subprocess.run(  # noqa: S603 - fixed argument list, interpreters found above
        [python, "-I", "-c", CHILD, source],
        env=env, capture_output=True, text=True, check=False, timeout=120,
    )
    output = (done.stdout + done.stderr).strip()
    return done.returncode == 0, output


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: load_matrix.py <libricemath_roots_capi.so> <python-source-dir>", file=sys.stderr)
        return 2
    lib, source = sys.argv[1], sys.argv[2]
    if not Path(lib).is_file():
        print(f"ERROR: library not found: {lib}", file=sys.stderr)
        return 1
    ran: list[str] = []
    missing: list[str] = []
    failed: list[str] = []
    for minor in VERSIONS:
        paths = candidates(minor)
        if not paths:
            missing.append(f"3.{minor}")
            print(f"python 3.{minor}: not found")
            continue
        ok, output = run(paths[0], lib, source)
        if ok:
            ran.append(f"3.{minor}")
            print(f"python 3.{minor}: ran ({paths[0]}): {output}")
        else:
            failed.append(f"3.{minor}")
            print(f"python 3.{minor}: FAILED ({paths[0]}):\n{output}", file=sys.stderr)
    print(f"ran: {', '.join(ran) or 'none'}; not found: {', '.join(missing) or 'none'}")
    if failed:
        print(f"ERROR: load failed on {', '.join(failed)}", file=sys.stderr)
        return 1
    below_314 = [v for v in ran if v != "3.14"]
    if not below_314 and any(v != "3.14" for v in missing + ["3.14"] if v not in ran):
        pass
    if not below_314 and missing != ["3.14"] and missing != [] and len(missing) == len(VERSIONS):
        pass
    if not below_314 and not any(v in ("3.11", "3.12", "3.13") for v in missing):
        print("ERROR: no version below 3.14 ran although one is on this box", file=sys.stderr)
        return 1
    if not ran:
        print("ERROR: no Python 3.11 to 3.14 was found on this box", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
