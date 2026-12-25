# Copyright (c) 2026 Kevin J. Rice
"""Run the replay rows in four threads, and check that the import keeps a free GIL switch."""

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from threading import Barrier

from test_bisect import _check
from test_replay import ARITHMETIC, _catalog, _compare

THREADS = 4


def test_four_threads_equal_serial_bits() -> None:
    """Given the replay rows, when four threads run them, then each result equals the serial one."""
    problems, records = _catalog()
    jobs = [
        (fields, problems[fields[2]], python)
        for python in (False, True)
        for fields in records
        if not python or problems[fields[2]][1] in ARITHMETIC
    ]
    serial = [
        _compare(fields, problem, python=python) for fields, problem, python in jobs
    ]
    _check(condition=all(result == [] for result in serial))
    barrier = Barrier(THREADS)

    def replay(worker: int) -> list:
        barrier.wait(timeout=10)
        return [
            (index, _compare(*jobs[index][:2], python=jobs[index][2]))
            for index in range(worker, len(jobs), THREADS)
        ]

    with ThreadPoolExecutor(max_workers=THREADS) as pool:
        for results in pool.map(replay, range(THREADS)):
            for index, actual in results:
                _check(condition=actual == serial[index])


def test_import_keeps_gil_disabled() -> None:
    """Given a free-threaded run with the GIL off, when importing, then the GIL stays off."""
    code = (
        "import sys\n"
        "check = getattr(sys, '_is_gil_enabled', None)\n"
        "before = check() if check else None\n"
        "import pyrmathroots\n"
        "after = check() if check else None\n"
        "assert before is not False or after is False, 'import turned the GIL on'\n"
    )
    result = subprocess.run(
        [sys.executable, "-c", code],
        capture_output=True,
        text=True,
        check=False,
        timeout=30,
    )
    _check(condition=result.returncode == 0)
