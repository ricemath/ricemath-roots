# Copyright (c) 2026 Kevin J. Rice
"""Typed scalar bisection wrappers and immutable out records."""

import ctypes as ct
from collections.abc import Callable
from dataclasses import dataclass
from enum import IntEnum
from numbers import Real
from types import TracebackType

Function = Callable[[float], float]

from . import _errors as errors
from . import _native as native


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
    options = native.ABI[""][0]()
    native.LIB.rm_roots_options_default(ct.byref(options))
    return Options(options.xtol, options.rtol, options.max_iter)


def default_options_f32() -> Options:
    """Return the C library's f32 defaults as exact Python floats."""
    options = native.ABI["_f32"][0]()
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
    f: Function,
    a: float,
    b: float,
    options: Options,
    *,
    suffix: str,
) -> Root:
    opts_type, out_type, err_type, cb_type = native.ABI[suffix]
    failures = _Capture()

    def callback(x: float, _ctx: int | None) -> float:
        with failures:
            return _real(f(x))
        return float("nan")

    out, err = out_type(), err_type()
    if options.max_iter != ct.c_uint32(options.max_iter).value:
        raise errors.InvalidInputError(3, reason="max_iter must fit uint32_t")
    opts = opts_type(options.xtol, options.rtol, options.max_iter)
    solve = getattr(native.LIB, f"rm_roots_bisect_detail{suffix}")
    status = solve(
        cb_type(callback),
        None,
        a,
        b,
        ct.byref(opts),
        ct.byref(out),
        ct.byref(err),
    )
    if failures.error is not None:
        raise failures.error
    if status:
        kind = {
            1: errors.NoSignChangeError,
            2: errors.NonFiniteValueError,
            3: errors.InvalidInputError,
            4: errors.IterationLimitError,
        }.get(status, errors.RootsError)
        fields = {key: getattr(err, key) for key in kind.__annotations__ if hasattr(err, key)}
        if kind is errors.InvalidInputError:
            fields["reason"] = err.reason.decode()
        if kind is errors.IterationLimitError:
            fields.update(
                best=err.x,
                iterations=out.iterations,
                evaluations=out.evaluations,
            )
        raise kind(status, **fields)
    values = {key: getattr(out, key) for key in Root.__annotations__}
    return Root(**dict(values, stop=Stop(out.stop)))


def bisect(f: Function, a: float, b: float, options: Options | None = None) -> Root:
    """Find a root in a bracket using f64 bisection."""
    return _solve(f, a, b, default_options() if options is None else options, suffix="")


def bisect_f32(
    f: Function,
    a: float,
    b: float,
    options: Options | None = None,
) -> Root:
    """Find a root with f32 inputs and outputs, evaluating f with Python floats."""
    return _solve(f, a, b, default_options_f32() if options is None else options, suffix="_f32")
