#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the overhead benchmark, verify its quick output."""

import os
import subprocess
import sys
import time
from pathlib import Path

from test_bisect import check

SCRIPT = Path(__file__).resolve().parents[1] / "bench" / "overhead.py"
TIME_LIMIT, ROW_COUNT, COLUMNS = 10.0, 4, 4
CODE = (
    "import os, runpy, sys\n"
    "sys.argv = ['overhead.py', '--quick']\n"
    "runpy.run_path(os.environ['BENCH_SCRIPT'], run_name='__main__')\n"
)


def test_quick_benchmark() -> None:
    """When run with --quick, then it prints the header, 4 positive rows and a machine line."""
    start = time.monotonic()
    run = subprocess.run(
        [
            sys.executable,
            "-c",
            "import os;exec(os.environ['BENCH_CODE'])",
        ],
        capture_output=True,
        text=True,
        check=True,
        timeout=TIME_LIMIT,
        env=os.environ | {"BENCH_SCRIPT": str(SCRIPT), "BENCH_CODE": CODE},
    )
    check(condition=time.monotonic() - start < TIME_LIMIT)
    lines = run.stdout.splitlines()
    check(condition=lines[0] == "| function | ctypes ns/call | pyo3 ns/call | ratio |")
    body = [line for line in lines[2:] if line.startswith("|")]
    check(condition=len(body) == ROW_COUNT)
    for line in body:
        cells = [c.strip() for c in line.strip("|").split("|")]
        check(condition=len(cells) == COLUMNS and all(float(c) > 0 for c in cells[1:]))
    check(condition=lines[-1].startswith("Machine: "))
