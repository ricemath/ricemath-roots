#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Exercise independent native calls and Python callbacks from eight threads."""

from concurrent.futures import ThreadPoolExecutor
from threading import Barrier
from time import monotonic

import pytest
import ricemath_roots as r
from test_bisect import _check
from test_replay import ARITHMETIC, _catalog, _compare

MAX_SECONDS = 20.0

# docs/c-api.md: no global state; calls on separate data may run concurrently.
# ctypes releases the Python lock during a C call and reacquires it for a Python callback.


def test_concurrent_catalog_bits() -> None:
    """Given eight threads, when replay runs four times, then match serial bits in 20 s."""
    start = monotonic()
    problems, records = _catalog()
    jobs = [
        (fields, problems[fields[2]], python)
        for python in (False, True)
        for fields in records
        if not python or problems[fields[2]][1] in ARITHMETIC
    ]
    serial = [_compare(fields, problem, python=python) for fields, problem, python in jobs]
    _check(condition=all(result == [] for result in serial))
    barrier = Barrier(8)

    def replay(worker: int) -> list:
        barrier.wait(timeout=10)
        return [
            (index, _compare(*jobs[index][:2], python=jobs[index][2]))
            for _ in range(4)
            for index in range(worker, len(jobs), 8)
        ]

    with ThreadPoolExecutor(max_workers=8) as pool:
        for results in pool.map(replay, range(8)):
            for index, actual in results:
                _check(condition=actual == serial[index])
    _check(condition=monotonic() - start < MAX_SECONDS)


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_callback_exception_is_local(suffix: str) -> None:
    """Given one failing callback, when eight calls overlap, then only its call raises."""
    solve = getattr(r, "brent" + suffix)
    serial = solve(lambda x: x * x - 2.0, 1.0, 2.0)
    barrier = Barrier(8)
    failure = RuntimeError("thread callback failure")

    def run(worker: int) -> r.Root:
        first = True

        def callback(x: float) -> float:
            nonlocal first
            if first:
                first = False
                barrier.wait(timeout=10)
            if worker == 0:
                raise failure
            return x * x - 2.0

        return solve(callback, 1.0, 2.0)

    with ThreadPoolExecutor(max_workers=8) as pool:
        futures = [pool.submit(run, worker) for worker in range(8)]
        with pytest.raises(RuntimeError, match="thread callback failure") as caught:
            futures[0].result()
        _check(condition=caught.value is failure)
        for future in futures[1:]:
            _check(condition=future.result() == serial)
        _check(condition=pool.submit(solve, lambda x: x * x - 2.0, 1.0, 2.0).result() == serial)
