"""Load pyrmathroots with its ctypes layer on each Python 3.11 to 3.14 found on this box, and solve.

Usage: python3 -I tools/python/load_matrix.py <libricemath_roots_capi.so> <source-dir>

Interpreters are looked up as `python3.N` on PATH and as `python3.N` under
~/.local/share/uv/python/cpython-3.N*/bin/. A missing version is printed as
not found and is no error. At least one version below 3.14 must run when one
is on the box; otherwise the check fails.
The solve is one equation, x^3 - 2x - 5 = 0 on [2, 3], through the ctypes backend.
"""

import os
import shutil
import signal
import sys
import tempfile
import time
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
    uv_root = Path.home() / ".local" / "share" / "uv" / "python"
    pattern = f"cpython-3.{minor}*/bin/python3.{minor}"
    found += sorted(str(p) for p in uv_root.glob(pattern) if os.access(p, os.X_OK))
    return found


def wait_for(pid: int, seconds: float) -> int:
    """Wait for the child process; kill it after `seconds` and return its exit code."""
    deadline = time.monotonic() + seconds
    while True:
        done, status = os.waitpid(pid, os.WNOHANG)
        if done == pid:
            return os.waitstatus_to_exitcode(status)
        if time.monotonic() >= deadline:
            os.kill(pid, signal.SIGKILL)
            os.waitpid(pid, 0)
            return -signal.SIGKILL
        time.sleep(0.05)


def run(python: str, lib: str, source: str) -> tuple[bool, str]:
    """Run the load and the solve in one interpreter; return success and its output."""
    env = {
        "PATH": os.environ.get("PATH", ""),
        "PYRMATHROOTS_BACKEND": "ctypes",
        "RICEMATH_ROOTS_LIB": lib,
        "PYTHONDONTWRITEBYTECODE": "1",
    }
    # The interpreter is one of the paths found above; its output goes to temporary files.
    with tempfile.TemporaryFile() as out, tempfile.TemporaryFile() as err:
        pid = os.posix_spawnp(
            python,
            [python, "-I", "-c", CHILD, source],
            env,
            file_actions=[
                (os.POSIX_SPAWN_DUP2, out.fileno(), 1),
                (os.POSIX_SPAWN_DUP2, err.fileno(), 2),
            ],
        )
        code = wait_for(pid, 120)
        out.seek(0)
        err.seek(0)
        text = (out.read() + err.read()).decode("utf-8", errors="replace").strip()
    return code == 0, text


def main() -> int:
    """Run the load and solve on each version found; return 0 when the check passes."""
    if len(sys.argv) != 3:
        print(
            "usage: load_matrix.py <libricemath_roots_capi.so> <python-source-dir>", file=sys.stderr
        )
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
    # Failures returned above, so every version found below 3.14 has run.
    below_314_found = any(f"3.{m}" not in missing for m in (11, 12, 13))
    if not ran:
        print("ERROR: no Python 3.11 to 3.14 was found on this box", file=sys.stderr)
        return 1
    if below_314_found and not any(v != "3.14" for v in ran):
        print("ERROR: no version below 3.14 ran although one is on this box", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
