"""Given matching inputs, both Python bindings preserve solver results and errors."""

import math
import struct
from collections.abc import Callable

import pytest
import ricemath_roots as ctypes
import ricemath_roots_pyo3 as native


def polynomial(x: float) -> float:
    """Evaluate the shared cubic using Python arithmetic."""
    return x * x * x - 2 * x - 5


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_bisect(suffix: str) -> None:
    """Given a cubic, when solved, then every result field matches bits."""
    results = [getattr(module, "bisect" + suffix)(polynomial, 2, 3) for module in (ctypes, native)]
    for name in ("root", "value", "lo", "hi"):
        assert struct.pack("d", getattr(results[0], name)) == struct.pack(
            "d", getattr(results[1], name)
        )
    for name in ("iterations", "evaluations", "stop"):
        assert getattr(results[0], name) == getattr(results[1], name)


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_errors(suffix: str) -> None:
    """Given five failure cases, when solved, then exception fields agree."""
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
                    function, 2, end, module.Options(options.xtol, options.rtol, budget)
                )
            errors.append(caught.value)
        assert type(errors[0]).__name__ == type(errors[1]).__name__
        assert vars(errors[0]).keys() == vars(errors[1]).keys()
        for name, value in vars(errors[0]).items():
            other = getattr(errors[1], name)
            assert (
                isinstance(value, float) and math.isnan(value) and math.isnan(other)
            ) or value == other


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_callback(suffix: str) -> None:
    """Given a callback failure, when invoked, then preserve the original exception."""
    error = ValueError("callback failed")

    def fail(_x: float) -> float:
        raise error

    solve: Callable = getattr(native, "bisect" + suffix)
    with pytest.raises(ValueError) as caught:
        solve(fail, 2, 3)
    assert caught.value is error
    with pytest.raises(TypeError):
        solve(lambda _x: "invalid", 2, 3)
