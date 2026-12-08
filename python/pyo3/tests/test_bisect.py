#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given matching inputs, verify results, detailed errors and callback failures."""

import math
import struct
from unittest.mock import Mock

import pyrmathroots as ctypes
import pytest
from pyrmathroots import _native_pyo3 as native


def check(*, condition: bool) -> None:
    """Fail on an observable binding contract mismatch."""
    if not condition:
        pytest.fail("Package contract mismatch")


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_bisect(suffix: str) -> None:
    """When solving in either precision, then match ctypes bits and error fields."""

    def f(x: float) -> float:
        return x * x * x - 2 * x - 5

    solve = getattr(native, "bisect" + suffix)
    results = [getattr(module, "bisect" + suffix)(f, 2, 3) for module in (ctypes, native)]
    for name in ("root", "value", "lo", "hi", "iterations", "evaluations"):
        a, b = (getattr(result, name) for result in results)
        check(condition=struct.pack("d", a) == struct.pack("d", b))
    check(condition=int(results[0].stop) == int(results[1].stop))
    for function, end, budget in (
        (lambda x: x * x + 1, 3, 100),
        (f, 3, 0),
        (f, math.nan, 100),
        (lambda _x: math.nan, 3, 100),
        (f, 3, 1),
    ):
        errors = []
        for module in (ctypes, native):
            o = getattr(module, "default_options" + suffix)()
            fn = getattr(module, "bisect" + suffix)
            with pytest.raises(module.RootsError) as caught:
                fn(function, 2, end, module.Options(o.xtol, o.rtol, budget))
            errors.append(caught.value)
        check(condition=type(errors[0]).__name__ == type(errors[1]).__name__)
        check(condition=vars(errors[0]).keys() == vars(errors[1]).keys())
        detail = errors[1]
        check(condition=detail.status in (1, 2, 3, 4) and bool(detail.status_name))
        if isinstance(detail, native.NoSignChangeError):
            check(condition=detail.lo < detail.hi and detail.f_lo * detail.f_hi > 0)
        elif isinstance(detail, native.NonFiniteValueError):
            check(condition=math.isfinite(detail.x) and math.isnan(detail.value))
        elif isinstance(detail, native.InvalidInputError):
            check(condition=bool(detail.reason))
        elif isinstance(detail, native.IterationLimitError):
            check(condition=detail.lo <= detail.best <= detail.hi)
            check(condition=detail.iterations > 0 and detail.evaluations > detail.iterations)
        for name, v in vars(errors[0]).items():
            w = getattr(errors[1], name)
            check(condition=(isinstance(v, float) and math.isnan(v) and math.isnan(w)) or v == w)
    error = ValueError("callback failed")
    with pytest.raises(ValueError, match="callback failed") as caught:
        solve(Mock(side_effect=error), 2, 3)
    check(condition=caught.value is error)
    with pytest.raises(TypeError):
        solve(Mock(return_value="invalid"), 2, 3)
