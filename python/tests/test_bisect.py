#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given native bisection, verify bit patterns, detailed errors and Python callbacks."""

import math
import struct
from unittest.mock import Mock

import pytest
import ricemath_roots as r
from ricemath_roots import _native as native


def _check(*, condition: bool) -> None:
    if not condition:
        pytest.fail("Package contract mismatch")


def test_bisect() -> None:
    """Given both precisions, when solving, then match the Rust core."""

    def polynomial(x: float) -> float:
        return x * x * x - 2 * x - 5

    # One scalar Rust bisect run; f32 callbacks evaluate in f64 then round, per R9.
    error = ValueError("callback failed")
    bits64 = (0x4000C1A435082000, 0x3DA10E0000000000, 0x4000C1A435081000, 0x4000C1A435082000)
    for suffix, fmt, expected in (
        ("", "<Q", (*bits64, 39, 41, 2)),
        ("_f32", "<I", (1074138400, 3063151154, 1074138400, 1074138404, 20, 22, 2)),
    ):
        function = getattr(native.LIB, f"rm_roots_bisect_detail{suffix}")
        _check(condition=function.argtypes[-1] is native.ct.POINTER(native.ABI[suffix][2]))
        _check(condition=function.restype is native.ct.c_int32)
        solve = r.bisect_f32 if suffix else r.bisect
        opts = r.default_options_f32() if suffix else r.default_options()
        result = solve(polynomial, 2, 3)
        _check(condition=solve(polynomial, 2, 3, opts) == result)
        bits = tuple(
            struct.unpack(fmt, struct.pack("<f" if suffix else "<d", value))[0]
            for value in (result.root, result.value, result.lo, result.hi)
        )
        _check(condition=(*bits, result.iterations, result.evaluations, result.stop) == expected)
        stops = (r.Stop.NONE, r.Stop.EXACT_ZERO, r.Stop.TOLERANCE, r.Stop.NO_PROGRESS)
        _check(condition=stops == tuple(range(4)))
        no_sign = {"lo": 2, "hi": 3, "f_lo": 5, "f_hi": 10}
        invalid_end = {"reason": "the bracket ends must be finite"}
        partial = {"best": 2, "lo": 2, "hi": 2.5, "iterations": 1, "evaluations": 3}
        for function, end, budget, kind, fields in (
            (lambda x: x * x + 1, 3, 100, r.NoSignChangeError, no_sign),
            (polynomial, 3, 0, r.InvalidInputError, {"reason": "max_iter must be at least 1"}),
            (polynomial, math.nan, 100, r.InvalidInputError, invalid_end),
            (lambda _x: math.nan, 3, 100, r.NonFiniteValueError, {"x": 2}),
            (polynomial, 3, 1, r.IterationLimitError, partial),
        ):
            with pytest.raises(kind) as caught:
                solve(function, 2, end, r.Options(opts.xtol, opts.rtol, budget))
            if isinstance(caught.value, r.NoSignChangeError):
                _check(condition=(caught.value.f_lo, caught.value.f_hi) == (5, 10))
            if isinstance(caught.value, r.IterationLimitError):
                _check(condition=caught.value.best == partial["best"])
            if isinstance(caught.value, r.NonFiniteValueError):
                _check(condition=math.isnan(caught.value.value))
            _check(condition={key: getattr(caught.value, key) for key in fields} == fields)
        with pytest.raises(ValueError, match="callback failed") as caught:
            solve(Mock(side_effect=error), 2, 3)
        _check(condition=caught.value is error)
        with pytest.raises(TypeError, match="real number"):
            solve(Mock(return_value=None), 2, 3)
