#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Solve two equations and show structured errors from the Python binding."""

import math
import sys

import ricemath_roots as r


def cubic(x: float) -> float:
    """Evaluate the cubic used by the C example."""
    return x * x * x - 2.0 * x - 5.0


def main() -> None:
    """Write roots, evaluation counts, stop codes and error details."""
    for name, digits in (("brent", 15), ("itp_f32", 6)):
        result = getattr(r, name)(cubic, 2.0, 3.0)
        sys.stdout.write(
            f"{name}: root={result.root:.{digits}g} "
            f"evaluations={result.evaluations} stop={int(result.stop)}\n",
        )
    result = r.newton(lambda x: (math.cos(x) - x, -math.sin(x) - 1.0), 0.0, 1.0, 0.5)
    sys.stdout.write(
        f"newton: root={result.root:.15g} "
        f"evaluations={result.evaluations} stop={int(result.stop)}\n",
    )
    try:
        r.bisect(lambda x: x * x + 1.0, -1.0, 1.0)
    except r.NoSignChangeError as error:
        sys.stdout.write(
            f"bisect: status={error.status} ({error.status_name}) "
            f"f(lo)={error.f_lo:.15g} f(hi)={error.f_hi:.15g}\n",
        )
    defaults = r.default_options()
    try:
        r.bisect(cubic, 2.0, 3.0, r.Options(defaults.xtol, defaults.rtol, 0))
    except r.InvalidInputError as error:
        sys.stdout.write(
            f"bisect: status={error.status} ({error.status_name}) reason={error.reason}\n",
        )


if __name__ == "__main__":
    main()
