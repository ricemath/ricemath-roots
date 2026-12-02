#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given matching inputs, verify results, detailed errors and callback failures."""

import math
import struct
from unittest.mock import Mock

import pytest
import ricemath_roots as ctypes
import ricemath_roots_pyo3 as native


def _check(*, condition: bool) -> None:
    if not condition:
        pytest.fail("Package contract mismatch")


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_bisect(suffix: str) -> None:
    """When solving in either precision, then match ctypes bits and error fields."""

    def polynomial(x: float) -> float:
        return x * x * x - 2 * x - 5

    solve = getattr(native, "bisect" + suffix)
    results = [getattr(module, "bisect" + suffix)(polynomial, 2, 3) for module in (ctypes, native)]
    for name in ("root", "value", "lo", "hi", "iterations", "evaluations", "stop"):
        a, b = (getattr(result, name) for result in results)
        _check(
            condition=struct.pack("d", a) == struct.pack("d", b)
            if name != "stop"
            else int(a) == int(b),
        )
    for function, end, budget in (
        (lambda x: x * x + 1, 3, 100),
        (polynomial, 3, 0),
        (polynomial, math.nan, 100),
        (lambda _x: math.nan, 3, 100),
        (polynomial, 3, 1),
    ):
        errors = []
        for module in (ctypes, native):
            options = getattr(module, "default_options" + suffix)()
            with pytest.raises(module.RootsError) as caught:
                getattr(module, "bisect" + suffix)(
                    function,
                    2,
                    end,
                    module.Options(options.xtol, options.rtol, budget),
                )
            errors.append(caught.value)
        _check(condition=type(errors[0]).__name__ == type(errors[1]).__name__)
        _check(condition=vars(errors[0]).keys() == vars(errors[1]).keys())
        for name, value in vars(errors[0]).items():
            other = getattr(errors[1], name)
            _check(
                condition=(isinstance(value, float) and math.isnan(value) and math.isnan(other))
                or value == other,
            )
    error = ValueError("callback failed")
    with pytest.raises(ValueError, match="callback failed") as caught:
        solve(Mock(side_effect=error), 2, 3)
    _check(condition=caught.value is error)
    with pytest.raises(TypeError):
        solve(Mock(return_value="invalid"), 2, 3)
