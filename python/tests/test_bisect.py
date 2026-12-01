#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given native bisection, verify bit patterns, detailed errors and Python callbacks."""

import ctypes as ct
import math
import struct

import pytest
import ricemath_roots as roots
from ricemath_roots import _native as native


def test_bisect() -> None:
    """Given both precisions, when solving, then match the Rust core and plain C call."""
    # One scalar Rust bisect run; f32 callbacks evaluate in f64 then round, per R9.
    for suffix, fmt, expected in (
        (
            "",
            "<Q",
            (
                4611898929435910144,
                4440846100726808576,
                4611898929435906048,
                4611898929435910144,
                39,
                41,
                2,
            ),
        ),
        ("_f32", "<I", (1074138400, 3063151154, 1074138400, 1074138404, 20, 22, 2)),
    ):

        def polynomial(x: float) -> float:
            return x * x * x - 2 * x - 5

        solve = getattr(roots, f"bisect{suffix}")
        opts = getattr(roots, f"default_options{suffix}")()
        result = solve(polynomial, 2, 3)
        bits = tuple(
            struct.unpack(fmt, struct.pack("<f" if suffix else "<d", value))[0]
            for value in (result.root, result.value, result.lo, result.hi)
        )
        if (*bits, result.iterations, result.evaluations, result.stop) != expected:
            pytest.fail(f"Rust scalar mismatch: {result}")
        opt_type, out_type, _, callback = native.ABI[suffix]
        raw = getattr(native.LIB, f"rm_roots_bisect{suffix}")
        raw.argtypes = getattr(native.LIB, f"rm_roots_bisect_detail{suffix}").argtypes[:-1]
        raw.restype = ct.c_int32
        out, settings = out_type(), opt_type(opts.xtol, opts.rtol, opts.max_iter)
        status = raw(
            callback(lambda x, _ctx: polynomial(x)),
            None,
            2,
            3,
            ct.byref(settings),
            ct.byref(out),
        )
        if status or any(getattr(result, key) != getattr(out, key) for key in vars(result)):
            pytest.fail("Plain C call mismatch")
        for function, end, budget, kind, fields in (
            (
                lambda x: x * x + 1,
                3,
                100,
                roots.NoSignChangeError,
                {"lo": 2, "hi": 3, "f_lo": 5, "f_hi": 10},
            ),
            (polynomial, 3, 0, roots.InvalidInputError, {"reason": "max_iter must be at least 1"}),
            (
                polynomial,
                math.nan,
                100,
                roots.InvalidInputError,
                {"reason": "the bracket ends must be finite"},
            ),
            (lambda _x: math.inf, 3, 100, roots.NonFiniteValueError, {"x": 2, "value": math.inf}),
            (
                polynomial,
                3,
                1,
                roots.IterationLimitError,
                {"best": 2, "lo": 2, "hi": 2.5, "iterations": 1, "evaluations": 3},
            ),
        ):
            with pytest.raises(kind) as caught:
                solve(function, 2, end, roots.Options(opts.xtol, opts.rtol, budget))
            if any(getattr(caught.value, key) != value for key, value in fields.items()):
                pytest.fail(f"Wrong error details: {caught.value}")
        error = ValueError("callback failed")

        def fail(_x: float) -> float:
            raise error

        with pytest.raises(ValueError, match="callback failed") as caught:
            solve(fail, 2, 3)
        if caught.value is not error:
            pytest.fail("Callback exception identity lost")
        with pytest.raises(TypeError, match="real number"):
            solve(lambda _x: None, 2, 3)
