#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the C library, verify scalar behavior, error details and callback failures."""

import math
import struct

import pytest
import ricemath_roots as roots


def equal(actual: object, expected: object) -> None:
    """Fail with both values when a behavioral expectation is unmet."""
    if actual != expected:
        pytest.fail(f"{actual!r} != {expected!r}")


def polynomial(x: float) -> float:
    """Evaluate the C documentation's polynomial with Python arithmetic."""
    return x * x * x - 2 * x - 5


def test_scalar_bits() -> None:
    """Given Rust reference bits, when solving, then match values, bracket, counts and stop."""
    # Recorded from one scalar Rust bisect run; f32 callbacks evaluate in f64 then round (R9).
    for solve, fmt, expected, counts in (
        (
            roots.bisect,
            "<d",
            ("00200835a4c10040", "00000000000ea13d", "00100835a4c10040", "00200835a4c10040"),
            (39, 41, roots.Stop.TOLERANCE),
        ),
        (
            roots.bisect_f32,
            "<f",
            ("200d0640", "32fa93b6", "200d0640", "240d0640"),
            (20, 22, roots.Stop.TOLERANCE),
        ),
    ):
        result = solve(polynomial, 2, 3)
        equal(
            tuple(
                struct.pack(fmt, v).hex() for v in (result.root, result.value, result.lo, result.hi)
            ),
            expected,
        )
        equal((result.iterations, result.evaluations, result.stop), counts)


def test_errors() -> None:
    """Given five C smoke cases, when solving, then expose matching status and detail fields."""
    for solve, defaults in (
        (roots.bisect, roots.default_options),
        (roots.bisect_f32, roots.default_options_f32),
    ):
        options = defaults()
        with pytest.raises(roots.NoSignChangeError) as caught:
            solve(lambda x: x * x + 1, -1, 1)
        equal((caught.value.status, caught.value.status_name), (1, "no_sign_change"))
        equal(
            (caught.value.lo, caught.value.hi, caught.value.f_lo, caught.value.f_hi),
            (-1, 1, 2, 2),
        )
        for end, budget, reason in (
            (3, 0, "max_iter must be at least 1"),
            (math.nan, 100, "the bracket ends must be finite"),
        ):
            with pytest.raises(roots.InvalidInputError) as invalid:
                solve(polynomial, 2, end, roots.Options(options.xtol, options.rtol, budget))
            equal(invalid.value.reason, reason)
        with pytest.raises(roots.NonFiniteValueError) as nonfinite:
            solve(lambda _x: math.nan, 2, 3)
        equal(nonfinite.value.x, 2)
        equal(math.isnan(nonfinite.value.value), expected=True)
        with pytest.raises(roots.IterationLimitError) as limit:
            solve(polynomial, 2, 3, roots.Options(options.xtol, options.rtol, 1))
        equal(
            (
                limit.value.best,
                limit.value.lo,
                limit.value.hi,
                limit.value.iterations,
                limit.value.evaluations,
            ),
            (2, 2, 2.5, 1, 3),
        )


def test_callback_errors() -> None:
    """Given failing callbacks, when solving, then preserve exceptions and reject nonreal values."""
    error = ValueError("callback failed")

    def fail(_x: float) -> float:
        raise error

    for solve in (roots.bisect, roots.bisect_f32):
        with pytest.raises(ValueError, match="callback failed") as caught:
            solve(fail, 2, 3)
        equal(caught.value is error, expected=True)

        def bad(_x: float) -> str:
            return "invalid"

        with pytest.raises(TypeError, match="real number"):
            solve(bad, 2, 3)
