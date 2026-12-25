# Copyright (c) 2026 Kevin J. Rice
"""All roots of a polynomial with real coefficients, over the C library (ctypes).

Coefficients of `polynomial_roots` and `polynomial_root_errors` start with the constant term.
`quadratic_roots` and `cubic_roots` take the usual names (`a` is the leading coefficient).
Each function has an `_f32` twin. The roots come as a list of `complex`.
"""

import ctypes as ct
from collections.abc import Sequence
from itertools import starmap

from . import _native as native
from ._solvers import (
    InvalidInputError,
    IterationLimitError,
    RootsError,
    _raise_status,
)

_USIZE = ct.c_size_t


def _bind(function: object, argtypes: list[object], restype: object) -> None:
    function.argtypes = argtypes  # type: ignore[attr-defined]
    function.restype = restype  # type: ignore[attr-defined]


def _declare() -> None:
    lib = native.LIB
    for suffix, scalar in (("", ct.c_double), ("_f32", ct.c_float)):
        detail = ct.POINTER(native.ABI[suffix][2])
        pointer, const = ct.POINTER(scalar), ct.POINTER(scalar)
        for name, args in (
            ("quadratic", [scalar] * 3 + [pointer, pointer]),
            ("cubic", [scalar] * 4 + [pointer, pointer]),
            (
                "polynomial",
                [
                    const,
                    _USIZE,
                    pointer,
                    pointer,
                    pointer,
                    _USIZE,
                    ct.c_uint32,
                    ct.POINTER(ct.c_uint32),
                ],
            ),
            ("polynomial_errors", [const, _USIZE, const, const, pointer]),
        ):
            _bind(getattr(lib, f"rm_roots_{name}{suffix}"), [*args, detail], ct.c_int32)
    _bind(lib.rm_roots_polynomial_work_len, [_USIZE], _USIZE)


_declare()


class _Counts(ct.Structure):
    _fields_ = (("iterations", ct.c_uint32), ("evaluations", ct.c_uint32))


def _check(status: int, detail: ct.Structure) -> None:
    # Status 4 is raised as IterationLimitError with the partial roots; the field names follow
    # the other solvers (best, lo, hi).
    _raise_status(status, detail, _Counts(0, 0))  # type: ignore[arg-type]


def _array(values: Sequence[float], scalar: type) -> ct.Array:  # type: ignore[type-arg]
    return (scalar * len(values))(*values)  # type: ignore[operator]


def _pairs(re: ct.Array, im: ct.Array) -> list[complex]:
    return list(starmap(complex, zip(re, im, strict=True)))


def _small(name: str, suffix: str, count: int, values: Sequence[float]) -> list[complex]:
    scalar = ct.c_float if suffix else ct.c_double
    detail = native.ABI[suffix][2]()
    re, im = (scalar * count)(), (scalar * count)()
    status = getattr(native.LIB, f"rm_roots_{name}{suffix}")(*values, re, im, ct.byref(detail))
    _check(status, detail)
    return _pairs(re, im)


def work_len(degree: int) -> int:
    """Return the work buffer length in elements for a polynomial of this degree."""
    return int(native.LIB.rm_roots_polynomial_work_len(degree))


polynomial_roots_work_len = work_len


def _roots(coefficients: Sequence[float], suffix: str, max_iter: int) -> list[complex]:
    scalar = ct.c_float if suffix else ct.c_double
    detail = native.ABI[suffix][2]()
    count = len(coefficients)
    n = max(count - 1, 0)
    c = _array(coefficients, scalar)
    re, im = (scalar * n)(), (scalar * n)()
    work = (scalar * work_len(n))()
    sweeps = ct.c_uint32(0)
    status = getattr(native.LIB, f"rm_roots_polynomial{suffix}")(
        c, count, re, im, work, len(work), max_iter, ct.byref(sweeps), ct.byref(detail)
    )
    _check(status, detail)
    return _pairs(re, im)


def _errors(coefficients: Sequence[float], roots: Sequence[complex], suffix: str) -> list[float]:
    scalar = ct.c_float if suffix else ct.c_double
    detail = native.ABI[suffix][2]()
    count = len(coefficients)
    n = max(count - 1, 0)
    re = _array([z.real for z in roots], scalar)
    im = _array([z.imag for z in roots], scalar)
    out = (scalar * n)()
    if len(roots) != n:
        raise InvalidInputError(3, reason="roots must have len(coefficients) - 1 elements")
    status = getattr(native.LIB, f"rm_roots_polynomial_errors{suffix}")(
        _array(coefficients, scalar), count, re, im, out, ct.byref(detail)
    )
    _check(status, detail)
    return list(out)


def quadratic_roots(a: float, b: float, c: float) -> list[complex]:
    """Return the two roots of `a x^2 + b x + c`; raise InvalidInputError for `a = 0`."""
    return _small("quadratic", "", 2, (a, b, c))


def quadratic_roots_f32(a: float, b: float, c: float) -> list[complex]:
    """Return the two roots of `a x^2 + b x + c` in single precision."""
    return _small("quadratic", "_f32", 2, (a, b, c))


def cubic_roots(a: float, b: float, c: float, d: float) -> list[complex]:
    """Return the three roots of `a x^3 + b x^2 + c x + d`."""
    return _small("cubic", "", 3, (a, b, c, d))


def cubic_roots_f32(a: float, b: float, c: float, d: float) -> list[complex]:
    """Return the three roots of `a x^3 + b x^2 + c x + d` in single precision."""
    return _small("cubic", "_f32", 3, (a, b, c, d))


def polynomial_roots(coefficients: Sequence[float], max_iter: int = 100) -> list[complex]:
    """Return all roots of the polynomial (constant term first); `max_iter` is at least 1."""
    return _roots(coefficients, "", max_iter)


def polynomial_roots_f32(coefficients: Sequence[float], max_iter: int = 100) -> list[complex]:
    """Return all roots of the polynomial in single precision."""
    return _roots(coefficients, "_f32", max_iter)


def polynomial_root_errors(coefficients: Sequence[float], roots: Sequence[complex]) -> list[float]:
    """Return a distance bound for each given root of the polynomial."""
    return _errors(coefficients, roots, "")


def polynomial_root_errors_f32(
    coefficients: Sequence[float], roots: Sequence[complex]
) -> list[float]:
    """Return a distance bound for each given root, in single precision."""
    return _errors(coefficients, roots, "_f32")


__all__ = [
    "InvalidInputError",
    "IterationLimitError",
    "RootsError",
    "cubic_roots",
    "cubic_roots_f32",
    "polynomial_root_errors",
    "polynomial_root_errors_f32",
    "polynomial_roots",
    "polynomial_roots_f32",
    "polynomial_roots_work_len",
    "quadratic_roots",
    "quadratic_roots_f32",
    "work_len",
]
