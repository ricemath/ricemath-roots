# Copyright (c) 2026 Kevin J. Rice
"""Exact real root counts and isolation for integer polynomials, over the C library (ctypes).

Coefficients are a list of `int`, constant term first, degree at most 30. The status
`Overflow` of the C library raises `OverflowError`.
"""

# Annotations are not evaluated at load time: ct.Array[...] in signatures loads on 3.11 to 3.13.
from __future__ import annotations

import ctypes as ct
import importlib
from itertools import chain
from typing import TYPE_CHECKING

from ._solvers import InvalidInputError, RootsError

if TYPE_CHECKING:
    from collections.abc import Sequence

_I64 = 1 << 63
_state: dict[str, ct.CDLL] = {}
_CAP = 31


class _Refined(ct.Structure):
    _fields_ = [("root", ct.c_double), ("width", ct.c_double)]


def _lib() -> ct.CDLL:
    if "lib" not in _state:
        native = importlib.import_module(f"{__package__}._native")
        library = native.load()
        err = native.ABI[""][2]
        _state["err"] = err  # type: ignore[assignment]
        _state["lib"] = library
    return _state["lib"]


def _check(status: int, err: ct.Structure) -> None:
    if status == 0:
        return
    if status == 8:
        message = "exact integer arithmetic overflowed"
        raise OverflowError(message)
    reason = bytes(err.reason).split(b"\0", 1)[0].decode()  # type: ignore[attr-defined]
    if status == 3:
        raise InvalidInputError(status, reason=reason)
    raise RootsError(status, reason=reason)


def _coeffs(c: Sequence[int]) -> tuple[ct.Array[ct.c_int64], int]:
    values = list(c)
    for v in values:
        if not isinstance(v, int) or isinstance(v, bool):
            message = "coefficients must be int"
            raise TypeError(message)
        if not -_I64 <= v < _I64:
            message = "coefficient does not fit in int64"
            raise OverflowError(message)
    return (ct.c_int64 * max(len(values), 1))(*values), len(values)


def _call(name: str, argtypes: list[object], *args: object) -> None:
    library = _lib()
    err = _state["err"]()  # type: ignore[operator]
    function = getattr(library, f"rm_roots_{name}")
    function.argtypes = [*argtypes, ct.POINTER(_state["err"])]  # type: ignore[arg-type]
    _check(function(*args, ct.byref(err)), err)


_P64 = ct.POINTER(ct.c_int64)


def _count(name: str, c: Sequence[int]) -> int:
    arr, n = _coeffs(c)
    out = ct.c_uint32(0)
    _call(name, [_P64, ct.c_size_t, ct.POINTER(ct.c_uint32)], arr, n, ct.byref(out))
    return out.value


def count_real_roots(c: Sequence[int]) -> int:
    """Return the number of distinct real roots of the polynomial `c`."""
    return _count("count_real_roots", c)


def count_positive_roots(c: Sequence[int]) -> int:
    """Return the number of distinct positive real roots of `c`."""
    return _count("count_positive_roots", c)


def count_negative_roots(c: Sequence[int]) -> int:
    """Return the number of distinct negative real roots of `c`."""
    return _count("count_negative_roots", c)


def sign_changes(c: Sequence[int]) -> int:
    """Return the sign changes of the coefficients (Descartes' rule)."""
    return _count("sign_changes", c)


def has_multiple_root(c: Sequence[int]) -> bool:
    """Return True when the polynomial `c` has a multiple root."""
    arr, n = _coeffs(c)
    out = ct.c_int32(0)
    _call("has_multiple_root", [_P64, ct.c_size_t, ct.POINTER(ct.c_int32)], arr, n, ct.byref(out))
    return bool(out.value)


def root_bound(c: Sequence[int]) -> float:
    """Return B so that every real root x of `c` has abs(x) < B."""
    arr, n = _coeffs(c)
    out = ct.c_double(0.0)
    _call("root_bound", [_P64, ct.c_size_t, ct.POINTER(ct.c_double)], arr, n, ct.byref(out))
    return out.value


def count_real_roots_rational(num: Sequence[int], den: Sequence[int]) -> int:
    """Return the number of distinct real roots of `num/den`."""
    a, an = _coeffs(num)
    b, bn = _coeffs(den)
    out = ct.c_uint32(0)
    types = [_P64, ct.c_size_t, _P64, ct.c_size_t, ct.POINTER(ct.c_uint32)]
    _call("count_real_roots_rational", types, a, an, b, bn, ct.byref(out))
    return out.value


def count_real_roots_in(c: Sequence[int], a: tuple[int, int], b: tuple[int, int]) -> int:
    """Return the number of distinct real roots of `c` in (a, b], ends as (num, den)."""
    arr, n = _coeffs(c)
    ends = [*a, *b]
    for v in ends:
        if not -_I64 <= v < _I64:
            message = "interval end does not fit in int64"
            raise OverflowError(message)
    out = ct.c_uint32(0)
    types = [_P64, ct.c_size_t, *[ct.c_int64] * 4, ct.POINTER(ct.c_uint32)]
    _call("count_real_roots_in", types, arr, n, *ends, ct.byref(out))
    return out.value


def count_real_roots_in_rational(
    num: Sequence[int], den: Sequence[int], a: tuple[int, int], b: tuple[int, int]
) -> int:
    """Return the number of distinct real roots of `num/den` in (a, b]."""
    x, xn = _coeffs(num)
    y, yn = _coeffs(den)
    ends = [*a, *b]
    for v in ends:
        if not -_I64 <= v < _I64:
            message = "interval end does not fit in int64"
            raise OverflowError(message)
    out = ct.c_uint32(0)
    types = [_P64, ct.c_size_t, _P64, ct.c_size_t, *[ct.c_int64] * 4, ct.POINTER(ct.c_uint32)]
    _call("count_real_roots_in_rational", types, x, xn, y, yn, *ends, ct.byref(out))
    return out.value


def isolate_real_roots(c: Sequence[int]) -> list[tuple[float, float]]:
    """Return disjoint intervals (lo, hi], one real root in each, in increasing order."""
    arr, n = _coeffs(c)
    pairs = (ct.c_double * (2 * _CAP))()
    count = ct.c_size_t(0)
    types = [_P64, ct.c_size_t, ct.POINTER(ct.c_double), ct.c_size_t, ct.POINTER(ct.c_size_t)]
    _call("isolate_real_roots", types, arr, n, pairs, _CAP, ct.byref(count))
    return [(pairs[2 * i], pairs[2 * i + 1]) for i in range(count.value)]


def refine_real_roots(
    c: Sequence[int], intervals: Sequence[tuple[float, float]], tolerance: float
) -> list[tuple[float, float]]:
    """Refine isolating intervals; return (root, width) for each."""
    arr, n = _coeffs(c)
    m = len(intervals)
    flat = (ct.c_double * max(2 * m, 1))(*chain.from_iterable(intervals))
    out = (_Refined * _CAP)()
    count = ct.c_size_t(0)
    types = [
        _P64,
        ct.c_size_t,
        ct.POINTER(ct.c_double),
        ct.c_size_t,
        ct.c_double,
        ct.POINTER(_Refined),
        ct.c_size_t,
        ct.POINTER(ct.c_size_t),
    ]
    _call("refine_real_roots", types, arr, n, flat, m, tolerance, out, _CAP, ct.byref(count))
    return [(out[i].root, out[i].width) for i in range(count.value)]


def real_roots(c: Sequence[int]) -> list[tuple[float, float]]:
    """Return (root, width) for every distinct real root of `c`, in increasing order."""
    arr, n = _coeffs(c)
    out = (_Refined * _CAP)()
    count = ct.c_size_t(0)
    types = [_P64, ct.c_size_t, ct.POINTER(_Refined), ct.c_size_t, ct.POINTER(ct.c_size_t)]
    _call("real_roots", types, arr, n, out, _CAP, ct.byref(count))
    return [(out[i].root, out[i].width) for i in range(count.value)]
