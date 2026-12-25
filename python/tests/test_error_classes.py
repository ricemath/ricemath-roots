# Copyright (c) 2026 Kevin J. Rice
"""Check that each public solver error is caught by pyrmathroots.RootsError, in both precisions."""

import math

import pyrmathroots as r
import pytest


def _failing_cases() -> list:
    # Each case: a callback, two ends and the expected public error class.
    return [
        (lambda x: x * x + 1.0, -1.0, 1.0, r.NoSignChangeError),
        (lambda _x: math.nan, -1.0, 1.0, r.NonFiniteValueError),
        (lambda x: x, math.nan, 1.0, r.InvalidInputError),
    ]


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_public_errors_caught_by_roots_error(suffix: str) -> None:
    """Given failing inputs, when public bisect raises, then RootsError and the subclass catch it."""
    solve = getattr(r, "bisect" + suffix)
    for callback, lo, hi, kind in _failing_cases():
        with pytest.raises(r.RootsError) as caught:
            solve(callback, lo, hi, None)
        assert isinstance(caught.value, kind), (kind, type(caught.value))
        assert isinstance(caught.value, r.RootsError)
        assert issubclass(kind, r.RootsError)


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_expand_bracket_error_caught_by_roots_error(suffix: str) -> None:
    """Given a function with no sign change, when expand_bracket runs out of steps, then RootsError catches it."""
    solve = getattr(r, "expand_bracket" + suffix)
    with pytest.raises(r.RootsError) as caught:
        solve(lambda _x: 1.0, -1.0, 1.0, 2.0, 1)
    assert isinstance(caught.value, r.NoSignChangeError)
