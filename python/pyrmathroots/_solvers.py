# Copyright (c) 2026 Kevin J. Rice
"""Standard-library Python bindings to the ricemath-roots C library."""

import ctypes as ct
from collections.abc import Callable
from contextlib import AbstractContextManager
from dataclasses import dataclass
from numbers import Real
from typing import Protocol, cast

from . import _native as native
from ._stop import Stop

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


class NonFiniteValueError(RootsError):
    """The callback returned a nonfinite value at x."""


class InvalidInputError(RootsError):
    """The options or bracket are invalid."""


class IterationLimitError(RootsError):
    """The iteration budget expired; the partial bracket remains available."""


Function = Callable[[float], float]
FnD1 = Callable[[float], tuple[float, float]]
FnD2 = Callable[[float], tuple[float, float, float]]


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

    def __post_init__(self) -> None:
        """Turn a plain integer stop into its `Stop` member; a wrong integer raises ValueError."""
        object.__setattr__(self, "stop", Stop(self.stop))


@dataclass(frozen=True)
class Bracket:
    """Expanded interval, endpoint values and callback count."""

    lo: float
    hi: float
    f_lo: float
    f_hi: float
    evaluations: int


def default_options() -> Options:
    """Return the native f64 defaults."""
    return Options(*native.defaults(""))


def default_options_f32() -> Options:
    """Return the native f32 defaults."""
    return Options(*native.defaults("_f32"))


class _Capture(AbstractContextManager["_Capture"]):
    error: BaseException | None = None

    def __exit__(self, _kind: object, error: BaseException | None, _tb: object) -> bool:
        self.error = self.error or error
        return True


class _Output(Protocol):
    def __setitem__(self, index: int, value: float) -> None: ...


class _ErrorDetail(Protocol):
    reason: bytes
    x: float


class _IterationCounts(Protocol):
    iterations: int
    evaluations: int


def _raise_status(status: int, err: _ErrorDetail, out: _IterationCounts) -> None:
    if status:
        kinds = (NoSignChangeError, NonFiniteValueError, InvalidInputError, IterationLimitError)
        kind = kinds[status - 1] if 0 < status <= len(kinds) else RootsError
        keys = {1: ("lo", "hi", "f_lo", "f_hi"), 2: ("x", "value"), 4: ("lo", "hi")}
        fields = {key: getattr(err, key) for key in keys.get(status, ())}
        if kind is InvalidInputError:
            fields["reason"] = err.reason.decode()
        if kind is IterationLimitError:
            fields.update(best=err.x, iterations=out.iterations, evaluations=out.evaluations)
        raise kind(status, **fields)


def _values(value: object, output_count: int) -> tuple[float, ...]:
    values = value if output_count else (value,)
    if not isinstance(values, tuple) or len(values) != (output_count or 1):
        message = "callback must return a tuple with the required length"
        raise TypeError(message)
    if not all(isinstance(item, Real) for item in values):
        message = "callback must return a real number for each value"
        raise TypeError(message)
    return tuple(cast("Real", item).__float__() for item in values)


def _run(name: str, suffix: str, f: Callable, ends: tuple, args: tuple) -> Root | Bracket:
    _opts, _out, _err, cb_type, _bracket, d1, d2 = native.ABI[suffix]
    failures = _Capture()
    derivative = name in ("newton", "halley")
    cb_type = {"newton": d1, "halley": d2}.get(name, cb_type)

    def callback(x: float, _ctx: int | None, *outputs: _Output) -> float | None:
        if failures.error is None:
            with failures:
                converted = _values(f(x), len(outputs))
                if not derivative:
                    return converted[0]
                for pointer, item in zip(outputs, converted, strict=True):
                    pointer[0] = item
        return None if derivative else float("nan")

    try:
        return _run_native(name, suffix, (cb_type(callback), None), ends, args)
    finally:
        if failures.error is not None:
            raise failures.error


def _run_native(
    name: str,
    suffix: str,
    callback: tuple,
    ends: tuple,
    args: tuple,
) -> Root | Bracket:
    """Run an internal native callback through the package's result and error handling."""
    opts_type, out_type, err_type, _cb, bracket_type, _d1, _d2 = native.ABI[suffix]
    callback, ctx = callback
    expansion = name == "expand_bracket"
    out, err = (bracket_type if expansion else out_type)(), err_type()
    if expansion:
        factor, max_steps = args
        if max_steps != ct.c_uint32(max_steps).value:
            raise InvalidInputError(3, reason="max_steps must fit uint32_t")
        tail = (factor, max_steps)
    else:
        options, *start = args
        options = Options(*native.defaults(suffix)) if options is None else options
        if options.max_iter != ct.c_uint32(options.max_iter).value:
            raise InvalidInputError(3, reason="max_iter must fit uint32_t")
        opts = opts_type(options.xtol, options.rtol, options.max_iter)
        tail = (*start, ct.byref(opts))
    solve = getattr(native.LIB, f"rm_roots_{name}_detail{suffix}")
    status = solve(callback, ctx, *ends, *tail, ct.byref(out), ct.byref(err))
    _raise_status(status, err, out)
    if expansion:
        return Bracket(*(getattr(out, key) for key in Bracket.__annotations__))
    values = {key: getattr(out, key) for key in Root.__annotations__}
    return Root(**(values | {"stop": Stop(out.stop)}))


def _bracketing(name: str, counts: str) -> tuple[Callable, Callable]:
    def precision(suffix: str) -> Callable:
        def solve(f: Function, a: float, b: float, options: Options | None = None) -> Root:
            return cast("Root", _run(name, suffix, f, (a, b), (options,)))

        solve.__name__ = name + suffix
        solve.__doc__ = f"Solve with {name} in {'f32' if suffix else 'f64'}; {counts}."
        return solve

    return precision(""), precision("_f32")


def _derivative(name: str, suffix: str) -> Callable:
    def solve(
        f: FnD1 | FnD2,
        a: float,
        b: float,
        x0: float,
        options: Options | None = None,
    ) -> Root:
        return cast("Root", _run(name, suffix, f, (a, b), (options, x0)))

    solve.__name__ = name + suffix
    solve.__doc__ = (
        "Safeguarded solver: one callback per iteration, plus endpoints; derivatives count once."
    )
    return solve


def _expansion(suffix: str) -> Callable:
    def expand_bracket(
        f: Function,
        a: float,
        b: float,
        factor: float = 2.0,
        max_steps: int = 60,
    ) -> Bracket:
        return cast("Bracket", _run("expand_bracket", suffix, f, (a, b), (factor, max_steps)))

    expand_bracket.__name__ += suffix
    expand_bracket.__doc__ = "Expand about the centre; at most 2 + 2*max_steps evaluations."
    return expand_bracket


bisect, bisect_f32 = _bracketing("bisect", "two endpoints plus one evaluation per iteration")
brent, brent_f32 = _bracketing("brent", "endpoint evaluations plus one per iteration")
toms748, toms748_f32 = _bracketing(
    "toms748",
    "endpoints plus one evaluation in the first iteration, at most four later",
)
chandrupatla, chandrupatla_f32 = _bracketing(
    "chandrupatla",
    "one evaluation per iteration, plus endpoints",
)
itp, itp_f32 = _bracketing("itp", "up to two initial evaluations plus one per iteration")
ridders, ridders_f32 = _bracketing(
    "ridders",
    "two initial evaluations plus at most two per iteration",
)
newton = _derivative("newton", "")
newton_f32 = _derivative("newton", "_f32")
halley = _derivative("halley", "")
halley_f32 = _derivative("halley", "_f32")
expand_bracket = _expansion("")
expand_bracket_f32 = _expansion("_f32")
