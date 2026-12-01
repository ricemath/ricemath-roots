# Copyright (c) 2026 Kevin J. Rice
"""Typed scalar bisection wrappers and immutable result records."""

import ctypes as ct
from collections.abc import Callable
from dataclasses import dataclass
from enum import IntEnum
from numbers import Real
from types import TracebackType

from . import _native as native
from ._errors import (
    InvalidInputError,
    IterationLimitError,
    NonFiniteValueError,
    NoSignChangeError,
    RootsError,
)


class Stop(IntEnum):
    """Native solver termination reason."""

    NONE = 0
    EXACT_ZERO = 1
    TOLERANCE = 2
    NO_PROGRESS = 3


@dataclass(frozen=True)
class Options:
    """Absolute and relative tolerances, and the iteration budget."""

    xtol: float
    rtol: float
    max_iter: int


@dataclass(frozen=True)
class Root:
    """Root estimate, callback value, final bracket, counts and stop reason."""

    root: float
    value: float
    lo: float
    hi: float
    iterations: int
    evaluations: int
    stop: Stop


def default_options() -> Options:
    """Return the C library's f64 defaults."""
    options = native.Options64()
    native.LIB.rm_roots_options_default(ct.byref(options))
    return Options(options.xtol, options.rtol, options.max_iter)


def default_options_f32() -> Options:
    """Return the C library's f32 defaults as exact Python floats."""
    options = native.Options32()
    native.LIB.rm_roots_options_default_f32(ct.byref(options))
    return Options(options.xtol, options.rtol, options.max_iter)


class _Capture:
    error: BaseException | None = None

    def __enter__(self) -> None:
        pass

    def __exit__(
        self,
        _kind: type[BaseException] | None,
        error: BaseException | None,
        _traceback: TracebackType | None,
    ) -> bool:
        self.error = error
        return True


def _real(value: float) -> float:
    if not isinstance(value, Real):
        message = "callback must return a real number"
        raise TypeError(message)
    return float(value)


def _solve(
    f: Callable[[float], float],
    a: float,
    b: float,
    options: Options,
    *,
    single: bool,
) -> Root:
    callback_type, option_type, result_type, error_type, suffix = (
        (native.Fn32, native.Options32, native.Result32, native.Error32, "_f32")
        if single
        else (native.Fn64, native.Options64, native.Result64, native.Error64, "")
    )
    failures = _Capture()

    def callback(x: float, _ctx: int | None) -> float:
        with failures:
            return _real(f(x))
        return float("nan")

    result, detail = result_type(), error_type()
    if options.max_iter != ct.c_uint32(options.max_iter).value:
        raise InvalidInputError(3, reason="max_iter must fit uint32_t")
    settings = option_type(options.xtol, options.rtol, options.max_iter)
    status = getattr(native.LIB, f"rm_roots_bisect_detail{suffix}")(
        callback_type(callback),
        None,
        a,
        b,
        ct.byref(settings),
        ct.byref(result),
        ct.byref(detail),
    )
    if failures.error is not None:
        raise failures.error
    error_fields = {
        1: (NoSignChangeError, {key: getattr(detail, key) for key in ("lo", "hi", "f_lo", "f_hi")}),
        2: (NonFiniteValueError, {"x": detail.x, "value": detail.value}),
        3: (InvalidInputError, {"reason": detail.reason.decode()}),
        4: (
            IterationLimitError,
            {
                "best": detail.x,
                "lo": detail.lo,
                "hi": detail.hi,
                "iterations": result.iterations,
                "evaluations": result.evaluations,
            },
        ),
    }
    if status:
        error_class, fields = error_fields.get(status, (RootsError, {}))
        raise error_class(status, **fields)
    return Root(
        result.root,
        result.value,
        result.lo,
        result.hi,
        result.iterations,
        result.evaluations,
        Stop(result.stop),
    )


def bisect(f: Callable[[float], float], a: float, b: float, options: Options | None = None) -> Root:
    """Find a root in a bracket using f64 bisection."""
    return _solve(f, a, b, default_options() if options is None else options, single=False)


def bisect_f32(
    f: Callable[[float], float],
    a: float,
    b: float,
    options: Options | None = None,
) -> Root:
    """Find a root with f32 inputs and outputs, evaluating f with Python floats."""
    return _solve(f, a, b, default_options_f32() if options is None else options, single=True)
