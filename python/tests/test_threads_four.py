# Copyright (c) 2026 Kevin J. Rice
"""Run the replay rows in four threads, and check that the import keeps a free GIL switch."""

import importlib
import multiprocessing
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


def _import_in_fresh_process(queue: "multiprocessing.Queue[bool]") -> None:
    """Import the package and report whether the GIL switch stayed as it was."""
    check = getattr(sys, "_is_gil_enabled", None)
    before = check() if check else None
    importlib.import_module("pyrmathroots")
    after = check() if check else None
    queue.put(before is not False or after is False)


def test_import_keeps_gil_disabled() -> None:
    """Given a free-threaded run with the GIL off, when importing, then the GIL stays off."""
    context = multiprocessing.get_context("spawn")
    queue = context.Queue()
    child = context.Process(target=_import_in_fresh_process, args=(queue,))
    child.start()
    kept = queue.get(timeout=30)
    child.join(timeout=30)
    _check(condition=kept is True and child.exitcode == 0)
