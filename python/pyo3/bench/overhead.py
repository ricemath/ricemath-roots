#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Measure call overhead of the ctypes package against the pyo3 package."""

import argparse
import array
import platform
import sys
import timeit
from collections.abc import Callable

import pyrmathroots as ctypes_package
from pyrmathroots import _native_pyo3 as pyo3_package

LANES = 10_000
REPEATS = 5


def nanoseconds(call: Callable[[], object], number: int) -> float:
    """Return the median nanoseconds per call over several repeats."""
    times = sorted(timeit.repeat(call, number=number, repeat=REPEATS))
    return times[len(times) // 2] / number * 1e9


def rows(number: int, batches: int) -> list[tuple[str, float, float]]:
    """Measure every row of the table."""

    def poly(x: float) -> float:
        return x * x * x - 2 * x - 5

    cases = [
        ("bisect", lambda m: m.bisect(poly, 2.0, 3.0)),
        ("brent", lambda m: m.brent(poly, 2.0, 3.0)),
        ("expand_bracket", lambda m: m.expand_bracket(poly, 0.0, 1.0, 2.0, 60)),
    ]
    result = [
        (
            name,
            nanoseconds(lambda call=call: call(ctypes_package), number),
            nanoseconds(lambda call=call: call(pyo3_package), number),
        )
        for name, call in cases
    ]
    a, b = array.array("d", [2.0] * LANES), array.array("d", [3.0] * LANES)
    roots, statuses = array.array("d", [0.0] * LANES), array.array("i", [0] * LANES)

    result.append(
        (
            "bisect x10000 (loop vs batch)",
            nanoseconds(
                lambda: [pyo3_package.bisect(poly, 2.0, 3.0) for _ in range(LANES)],
                batches,
            ),
            nanoseconds(
                lambda: pyo3_package.bisect_batch(
                    lambda _first, xs: [poly(x) for x in xs], a, b, roots, statuses
                ),
                batches,
            ),
        ),
    )
    return result


def main() -> None:
    """Print the Markdown table and the machine line."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--quick", action="store_true", help="use fewer calls")
    quick = parser.parse_args().quick
    table = rows(20 if quick else 2000, 1 if quick else 5)
    sys.stdout.write("| function | ctypes ns/call | pyo3 ns/call | ratio |\n")
    sys.stdout.write("|---|---|---|---|\n")
    for name, first, second in table:
        sys.stdout.write(f"| {name} | {first:.0f} | {second:.0f} | {first / second:.2f} |\n")
    sys.stdout.write(
        f"Machine: {platform.machine()}, Python {platform.python_version()}, "
        f"batch kernel {pyo3_package.batch_kernel()}\n",
    )


if __name__ == "__main__":
    main()
