#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given scalar inputs, when bindings run, then match ctypes results and errors."""

import math
import struct
from unittest.mock import Mock

import pytest
import ricemath_roots as ctypes
import ricemath_roots_pyo3 as native
from test_bisect import check

NAMES = ["bisect", "brent", "toms748", "chandrupatla", "itp", "ridders", "newton", "halley"]


def values(x: float) -> tuple[float, float, float]:
    """Return the polynomial and its two derivatives."""
    return x * x * x - 2 * x - 5, 3 * x * x - 2, 6 * x


def equal(a: object, b: object) -> None:
    """Compare record fields including signed zeros and NaNs."""
    if isinstance(a, float) and isinstance(b, float):
        check(
            condition=(math.isnan(a) and math.isnan(b))
            or struct.pack("d", a) == struct.pack("d", b),
        )
    else:
        check(condition=a == b)


@pytest.mark.parametrize("name", NAMES)
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_solvers(name: str, suffix: str) -> None:
    """Given each solver and error case, when called, then match ctypes bits and fields."""
    count = {"newton": 2, "halley": 3}.get(name, 1)
    start = (2.5,) if count > 1 else ()

    def f(x: float) -> float | tuple[float, ...]:
        return values(x)[0] if count == 1 else values(x)[:count]

    results = [getattr(m, name + suffix)(f, 2, 3, *start) for m in (ctypes, native)]
    for field in ("root", "value", "lo", "hi", "iterations", "evaluations", "stop"):
        a, b = (getattr(r, field) for r in results)
        equal(int(a) if field == "stop" else a, int(b) if field == "stop" else b)
    for value, budget in ((1.0, 100), (None, 0), (math.nan, 100), (None, 1)):
        callback = (
            f if value is None else Mock(return_value=value if count == 1 else (value,) * count)
        )
        errors = []
        for module in (ctypes, native):
            o = getattr(module, "default_options" + suffix)()
            with pytest.raises(module.RootsError) as caught:
                getattr(module, name + suffix)(
                    callback,
                    2,
                    3,
                    *start,
                    module.Options(o.xtol, o.rtol, budget),
                )
            errors.append(caught.value)
        check(condition=type(errors[0]).__name__ == type(errors[1]).__name__)
        check(condition=vars(errors[0]).keys() == vars(errors[1]).keys())
        for field, a in vars(errors[0]).items():
            equal(a, getattr(errors[1], field))
    failure = ValueError("derivative callback failed")
    with pytest.raises(ValueError, match="derivative callback failed") as caught:
        getattr(native, name + suffix)(Mock(side_effect=failure), 2, 3, *start)
    check(condition=caught.value is failure)
    for invalid in ((), (1.0,), (1.0, "bad"), (1.0, 2.0, 3.0, 4.0)):
        with pytest.raises(TypeError):
            getattr(native, name + suffix)(Mock(return_value=invalid), 2, 3, *start)


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_expand(suffix: str) -> None:
    """Given a small interval, when expanded, then match ctypes bracket fields."""
    results = [
        getattr(m, "expand_bracket" + suffix)(lambda x: x - 3, -0.1, 0.1) for m in (ctypes, native)
    ]
    for field in ("lo", "hi", "f_lo", "f_hi", "evaluations"):
        equal(*(getattr(r, field) for r in results))
