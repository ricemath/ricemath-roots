# Copyright (c) 2026 Kevin J. Rice
"""Standard-library Python bindings to the ricemath-roots C library."""

import ctypes as ct
from collections.abc import Callable
from contextlib import AbstractContextManager
from dataclasses import dataclass
from enum import IntEnum
from numbers import Real

from . import _native as native
from ._native import LibraryNotFoundError

__all__ = [
    "InvalidInputError",
    "IterationLimitError",
    "LibraryNotFoundError",
    "NoSignChangeError",
    "NonFiniteValueError",
    "Options",
    "Root",
    "RootsError",
    "Stop",
    "bisect",
    "bisect_f32",
    "default_options",
    "default_options_f32",
]
__version__ = native.LIB.rm_roots_version().decode()


class RootsError(Exception):
    """A solver failure, with its native status name and detail fields."""

    def __init__(self, status: int, **fields: float | str) -> None:
        """Initialize the status and the fields specific to this failure."""
        self.status: int = status
        self.status_name: str = native.LIB.rm_roots_status_name(status).decode()
        self.__dict__.update(fields)
        super().__init__(self.status_name, fields)


class NoSignChangeError(RootsError):
    """The endpoint values have the same sign."""

    lo: float
    hi: float
    f_lo: float
    f_hi: float


class NonFiniteValueError(RootsError):
    """The callback returned a nonfinite value at x."""

    x: float
    value: float


class InvalidInputError(RootsError):
    """The options or bracket are invalid."""

    reason: str


class IterationLimitError(RootsError):
    """The iteration budget expired; the partial bracket remains available."""

    best: float
    lo: float
    hi: float
    iterations: int
    evaluations: int


Function = Callable[[float], float]


Stop = IntEnum("Stop", {"NONE": 0, "EXACT_ZERO": 1, "TOLERANCE": 2, "NO_PROGRESS": 3})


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


def _defaults(suffix: str) -> Options:
    """Read either precision's options from the C library."""
    options = native.ABI[suffix][0]()
    getattr(native.LIB, f"rm_roots_options_default{suffix}")(ct.byref(options))
    return Options(*(getattr(options, key) for key in Options.__annotations__))


def default_options() -> Options:
    """Return the native f64 defaults."""
    return _defaults("")


def default_options_f32() -> Options:
    """Return the native f32 defaults."""
    return _defaults("_f32")


class _Capture(AbstractContextManager["_Capture"]):
    error: BaseException | None = None

    def __exit__(self, _kind: object, error: BaseException | None, _tb: object) -> bool:
        self.error = self.error or error
        return True


def _solve(suffix: str, f: Function, a: float, b: float, options: Options | None = None) -> Root:
    options = _defaults(suffix) if options is None else options
    opts_type, out_type, err_type, cb_type = native.ABI[suffix]
    failures = _Capture()

    def callback(x: float, _ctx: int | None) -> float:
        if failures.error is not None:
            return float("nan")
        with failures:
            value = f(x)
            if isinstance(value, Real):
                return value.__float__()
            message = "callback must return a real number"
            raise TypeError(message)
        return float("nan")

    out, err = out_type(), err_type()
    if options.max_iter != ct.c_uint32(options.max_iter).value:
        raise InvalidInputError(3, reason="max_iter must fit uint32_t")
    opts = opts_type(options.xtol, options.rtol, options.max_iter)
    solve = getattr(native.LIB, f"rm_roots_bisect_detail{suffix}")
    status = solve(cb_type(callback), None, a, b, ct.byref(opts), ct.byref(out), ct.byref(err))
    if failures.error is not None:
        raise failures.error
    if status:
        kind = {
            1: NoSignChangeError,
            2: NonFiniteValueError,
            3: InvalidInputError,
            4: IterationLimitError,
        }.get(status, RootsError)
        fields = {key: getattr(err, key) for key in kind.__annotations__ if hasattr(err, key)}
        if kind is InvalidInputError:
            fields["reason"] = err.reason.decode()
        if kind is IterationLimitError:
            fields.update(best=err.x, iterations=out.iterations, evaluations=out.evaluations)
        raise kind(status, **fields)
    values = {key: getattr(out, key) for key in Root.__annotations__}
    return Root(**(values | {"stop": Stop(out.stop)}))


def bisect(f: Function, a: float, b: float, options: Options | None = None) -> Root:
    """Bisect a bracket using f64 arithmetic."""
    return _solve("", f, a, b, options)


def bisect_f32(f: Function, a: float, b: float, options: Options | None = None) -> Root:
    """Bisect a bracket using f32 arithmetic."""
    return _solve("_f32", f, a, b, options)
