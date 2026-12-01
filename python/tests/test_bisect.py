#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given native bisection, verify bit patterns, detailed errors and Python callbacks."""

import math
import struct

import pytest
import ricemath_roots as r


def test_bisect() -> None:
    """Given both precisions, when solving, then match the Rust core."""
    # One scalar Rust bisect run; f32 callbacks evaluate in f64 then round, per R9.
    assert (r.Stop.NONE, r.Stop.EXACT_ZERO, r.Stop.TOLERANCE, r.Stop.NO_PROGRESS) == (0, 1, 2, 3)
    error = ValueError("callback failed")

    def fail(_x: float) -> float:
        raise error

    bits64 = (0x4000C1A435082000, 0x3DA10E0000000000, 0x4000C1A435081000, 0x4000C1A435082000)
    for suffix, fmt, expected in (
        ("", "<Q", (*bits64, 39, 41, 2)),
        ("_f32", "<I", (1074138400, 3063151154, 1074138400, 1074138404, 20, 22, 2)),
    ):

        def polynomial(x: float) -> float:
            return x * x * x - 2 * x - 5

        solve = getattr(r, f"bisect{suffix}")
        opts = getattr(r, f"default_options{suffix}")()
        result = solve(polynomial, 2, 3)
        bits = tuple(
            struct.unpack(fmt, struct.pack("<f" if suffix else "<d", value))[0]
            for value in (result.root, result.value, result.lo, result.hi)
        )
        if (*bits, result.iterations, result.evaluations, result.stop) != expected:
            pytest.fail(f"Rust scalar mismatch: {result}")
        partial = {"best": 2, "lo": 2, "hi": 2.5, "iterations": 1, "evaluations": 3}
        for function, end, budget, kind, fields in (
            (
                lambda x: x * x + 1,
                3,
                100,
                r.NoSignChangeError,
                {"lo": 2, "hi": 3, "f_lo": 5, "f_hi": 10},
            ),
            (polynomial, 3, 0, r.InvalidInputError, {"reason": "max_iter must be at least 1"}),
            (
                polynomial,
                math.nan,
                100,
                r.InvalidInputError,
                {"reason": "the bracket ends must be finite"},
            ),
            (lambda _x: math.nan, 3, 100, r.NonFiniteValueError, {"x": 2}),
            (polynomial, 3, 1, r.IterationLimitError, partial),
        ):
            with pytest.raises(kind) as caught:
                solve(function, 2, end, r.Options(opts.xtol, opts.rtol, budget))
            if isinstance(caught.value, r.NonFiniteValueError) and not math.isnan(
                caught.value.value
            ):
                pytest.fail("Expected a NaN callback value")
            if isinstance(caught.value, r.NoSignChangeError):
                assert (caught.value.f_lo, caught.value.f_hi) == (5, 10)
            if isinstance(caught.value, r.IterationLimitError):
                assert caught.value.best == partial["best"]
            if any(getattr(caught.value, key) != value for key, value in fields.items()):
                pytest.fail(f"Wrong error details: {caught.value}")
        with pytest.raises(ValueError, match="callback failed") as caught:
            solve(fail, 2, 3)
        if caught.value is not error:
            pytest.fail("Callback exception identity lost")
        with pytest.raises(TypeError, match="real number"):
            solve(lambda _x: None, 2, 3)
