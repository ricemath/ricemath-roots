# Copyright Kevin J. Rice
"""Given the C library, verify scalar solver behavior and callback failures."""

import math

import pytest
import ricemath_roots as roots


def test_callback_exception() -> None:
    """Given a raising callback, when solving, then preserve its exception."""
    error = ValueError("callback failed")

    def fail(x: float) -> float:
        raise error

    with pytest.raises(ValueError) as caught:
        roots.bisect(fail, 2, 3)
    assert caught.value is error


def test_nonfinite_value() -> None:
    """Given NaN from a callback, when solving, then report the C error detail."""
    with pytest.raises(roots.NonFiniteValueError) as caught:
        roots.bisect(lambda x: math.nan, 2, 3)
    assert caught.value.x == 2
    assert math.isnan(caught.value.value)
