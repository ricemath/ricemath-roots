#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given buffer batches, when solved, then preserve scalar bits and atomic failures."""

import array
import math
from unittest.mock import Mock

import pytest
import ricemath_roots_pyo3 as native
from test_bisect import check
from test_solvers import equal

BATCH_CHUNK = 64


@pytest.mark.parametrize("name", ["bisect", "chandrupatla"])
@pytest.mark.parametrize(("suffix", "code"), [("", "d"), ("_f32", "f")])
@pytest.mark.parametrize("n", [0, 1, 63, 64, 65, 200])
@pytest.mark.parametrize("view", [False, True])
def test_batch(name: str, suffix: str, code: str, n: int, *, view: bool) -> None:
    """Given chunk boundaries and precisions, when solved, then match scalar roots and statuses."""
    parameters = [1 + 7 * k / 200 for k in range(n)]
    a, b, roots, statuses = (
        array.array(c, [v] * n) for c, v in ((code, 0), (code, 3), (code, -1), ("i", -1))
    )

    def callback(first: int, xs: list[float]) -> list[float]:
        check(condition=0 < len(xs) <= BATCH_CHUNK)
        return [x * x * x - parameters[first + j] for j, x in enumerate(xs)]

    args = [memoryview(v) if view else v for v in (a, b, roots, statuses)]
    check(condition=getattr(native, name + "_batch" + suffix)(callback, *args) is None)
    for k, root in enumerate(roots):
        equal(
            root,
            getattr(native, name + suffix)(lambda x, k=k: x * x * x - parameters[k], 0, 3).root,
        )
        check(condition=statuses[k] == 0)
    check(condition=isinstance(native.batch_kernel(), str) and bool(native.batch_kernel()))


@pytest.mark.parametrize("name", ["bisect_batch", "chandrupatla_batch"])
@pytest.mark.parametrize(("suffix", "code"), [("", "d"), ("_f32", "f")])
def test_errors(name: str, suffix: str, code: str) -> None:
    """Given bad lanes or buffers, when called, then return statuses or fail without writes."""
    solve = getattr(native, name + suffix)
    a, b, roots, statuses = (
        array.array(c, v)
        for c, v in ((code, [0, 0]), (code, [3, 3]), (code, [-1, -1]), ("i", [-1, -1]))
    )
    solve(
        lambda first, xs: [math.nan if first + j == 0 else x * x + 1 for j, x in enumerate(xs)],
        a,
        b,
        roots,
        statuses,
    )
    check(condition=list(statuses) == [2, 1] and all(math.isnan(x) for x in roots))
    for index in range(4):
        buffers = [
            array.array(code, [0, 0]),
            array.array(code, [3, 3]),
            array.array(code, [-1, -1]),
            array.array("i", [-1, -1]),
        ]
        buffers[index].append(0)
        before = [v.tobytes() for v in buffers]
        callback = Mock()
        with pytest.raises(native.LengthMismatchError) as caught:
            solve(callback, *buffers)
        check(condition=isinstance(caught.value, ValueError))
        check(
            condition=(caught.value.a, caught.value.b, caught.value.out)
            == (
                len(buffers[0]),
                len(buffers[1]),
                len(buffers[3]) if index == 3 else len(buffers[2]),
            ),
        )
        callback.assert_not_called()
        check(condition=before == [v.tobytes() for v in buffers])
    for callback, error in (
        (Mock(side_effect=RuntimeError("callback")), RuntimeError),
        (Mock(return_value=[]), ValueError),
        (Mock(return_value=["bad"]), TypeError),
    ):
        before = (roots.tobytes(), statuses.tobytes())
        with pytest.raises(error):
            solve(callback, a, b, roots, statuses)
        check(condition=before == (roots.tobytes(), statuses.tobytes()))
    for index in range(4):
        for invalid in (b"invalid", memoryview(array.array(code, [0] * 4))[::2]):
            buffers = [a, b, roots, statuses]
            buffers[index] = invalid
            callback = Mock()
            before = (roots.tobytes(), statuses.tobytes())
            with pytest.raises(BufferError):
                solve(callback, *buffers)
            callback.assert_not_called()
            check(condition=before == (roots.tobytes(), statuses.tobytes()))
