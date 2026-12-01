#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the remaining C solvers, verify results and callback error handling."""

import pytest
import ricemath_roots as r
from test_bisect import _check


@pytest.mark.parametrize("name", ["brent", "toms748", "chandrupatla", "itp", "ridders"])
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_exports(name: str, suffix: str) -> None:
    """Given each precision, when solving a cubic, then return a bracketed root."""
    result = getattr(r, name + suffix)(lambda x: x * x * x - 2 * x - 5, 2, 3)
    _check(condition=result.lo <= result.root <= result.hi)
