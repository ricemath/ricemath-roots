# Copyright (c) 2026 Kevin J. Rice
"""Systems of nonlinear equations over the C library (ctypes)."""

# Annotations are not evaluated at load time, so ctypes._SimpleCData[...] (subscriptable from
# 3.14 only) does not stop the package from loading on Python 3.11 to 3.13.
from __future__ import annotations

import ctypes as ct
import logging
from dataclasses import dataclass
from enum import IntEnum
from itertools import chain
from numbers import Real
from typing import TYPE_CHECKING

from . import _native as native
from ._solvers import InvalidInputError, _Capture, _raise_status

if TYPE_CHECKING:
    from collections.abc import Callable, MutableSequence, Sequence

_LOG = logging.getLogger(__name__)
MAX_UNKNOWNS = 50
MSG_EVALS = "max_evals must fit uint32_t"
MSG_SCALE = "scale and step need n values"
MSG_N = "n must be from 1 to 50"


SystemStop = IntEnum("SystemStop", "RESIDUAL STEP NO_PROGRESS EVALUATION_LIMIT", start=1)


@dataclass(frozen=True)
class SystemOptions:
    """Tolerances, call limit and optional per-unknown scales and difference steps."""

    f_tol: float
    x_tol: float
    max_evals: int
    scale: Sequence[float] | None = None
    step: Sequence[float] | None = None


@dataclass(frozen=True)
class SystemRoot:
    """The root `x`, the residual `f` there, and the run counters."""

    x: tuple[float, ...]
    f: tuple[float, ...]
    stop: SystemStop
    residual: float
    iterations: int
    evaluations: int
    jacobian_evaluations: int
    condition: float


def _types(suffix: str) -> tuple[type, type, type, type]:
    scalar = ct.c_float if suffix else ct.c_double
    pointer = ct.POINTER(scalar)
    options = type(
        "SystemOptionsC",
        (ct.Structure,),
        {
            "_fields_": [
                ("f_tol", scalar),
                ("x_tol", scalar),
                ("max_evals", ct.c_uint32),
                ("scale", pointer),
                ("step", pointer),
            ]
        },
    )
    result = type(
        "SystemResultC",
        (ct.Structure,),
        {
            "_fields_": [
                ("residual", scalar),
                ("condition", scalar),
                ("iterations", ct.c_uint32),
                ("evaluations", ct.c_uint32),
                ("jacobian_evaluations", ct.c_uint32),
                ("stop", ct.c_int32),
            ]
        },
    )
    callback = ct.CFUNCTYPE(ct.c_int32, pointer, pointer, ct.c_void_p)
    return scalar, options, result, callback


TYPES = {suffix: _types(suffix) for suffix in ("", "_f32")}


def _sig(fn: Callable, args: list, res: type | None) -> None:
    """Set the C signature of one library function."""
    for name, value in (("argtypes", args), ("restype", res)):
        setattr(fn, name, value)


def _declare() -> None:
    lib = native.LIB
    for suffix, (scalar, options, result, callback) in TYPES.items():
        error = native.ABI[suffix][2]
        defaults = getattr(lib, f"rm_roots_system_options_default{suffix}")
        _sig(defaults, [ct.POINTER(options)], ct.c_int32)
        head = [ct.c_void_p, ct.c_uint32, ct.POINTER(scalar), ct.POINTER(scalar)]
        tail = [ct.POINTER(options), ct.POINTER(scalar), ct.c_uint32]
        tail += [ct.POINTER(result), ct.POINTER(error)]
        plain = getattr(lib, f"rm_roots_solve_system{suffix}")
        _sig(plain, [callback, *head, *tail], ct.c_int32)
        jac = getattr(lib, f"rm_roots_solve_system_with_jacobian{suffix}")
        _sig(jac, [callback, callback, *head, *tail], ct.c_int32)
    _sig(lib.rm_roots_system_work_len, [ct.c_uint32], ct.c_uint32)


_declare()


def _defaults(suffix: str) -> SystemOptions:
    options = TYPES[suffix][1]()
    getattr(native.LIB, f"rm_roots_system_options_default{suffix}")(ct.byref(options))
    return SystemOptions(options.f_tol, options.x_tol, options.max_evals)


def default_system_options() -> SystemOptions:
    """Return the native f64 defaults of the system solvers."""
    return _defaults("")


def default_system_options_f32() -> SystemOptions:
    """Return the native f32 defaults of the system solvers."""
    return _defaults("_f32")


def _floats(values: object, count: int) -> list[float] | None:
    """Convert a callback result to `count` floats; None when it is not valid."""
    if values is None or isinstance(values, (str, bytes)):
        return None
    try:
        items = list(values)  # type: ignore[call-overload]
    except TypeError:
        return None
    if len(items) != count or not all(isinstance(v, Real) for v in items):
        return None
    return [float(v) for v in items]


def _array(scalar: type[ct._SimpleCData[float]], values: Sequence[float]) -> ct.Array:
    return (scalar * len(values))(*values)


def _flatten(rows: object, n: int) -> object:
    """Turn n rows of n values into one list; pass anything else through for the checker."""
    if (
        isinstance(rows, (list, tuple))
        and len(rows) == n
        and all(isinstance(r, (list, tuple)) for r in rows)
    ):
        return list(chain.from_iterable(rows))
    return rows


def _c_options(suffix: str, options: SystemOptions, n: int) -> tuple[ct.Structure, list[ct.Array]]:
    scalar, options_type = TYPES[suffix][0], TYPES[suffix][1]
    if options.max_evals != ct.c_uint32(options.max_evals).value:
        raise native_invalid(MSG_EVALS)
    copts = options_type(options.f_tol, options.x_tol, options.max_evals)
    keep = []
    for field, given in (("scale", options.scale), ("step", options.step)):
        if given is None:
            continue
        if len(given) != n:
            raise native_invalid(MSG_SCALE)
        array = _array(scalar, list(given))
        keep.append(array)
        setattr(copts, field, ct.cast(array, ct.POINTER(scalar)))
    return copts, keep


def _make(suffix: str, call: Callable, rows: int, n: int, failure: list) -> Callable:
    def callback(x: Sequence[float], out: MutableSequence[float], _ctx: object) -> int:
        if failure:
            return 0
        values = None
        capture = _Capture()
        with capture:
            values = _floats(call(tuple(x[i] for i in range(n))), rows)
        if capture.error is not None:
            _LOG.debug("system callback failed; kept for the caller", exc_info=capture.error)
            failure.append(capture.error)
            return 0
        if values is None:
            return 0
        for i, value in enumerate(values):
            out[i] = value
        return 1

    return TYPES[suffix][3](callback)


def _run(
    suffix: str,
    f: Callable,
    jac: Callable | None,
    x0: Sequence[float],
    options: SystemOptions | None,
) -> SystemRoot:
    scalar, _options_type, result_type, _callback = TYPES[suffix]
    n = len(x0)
    if not 1 <= n <= MAX_UNKNOWNS:
        raise native_invalid(MSG_N)
    copts, _keep = _c_options(suffix, _defaults(suffix) if options is None else options, n)
    failure: list[BaseException] = []
    x = _array(scalar, list(x0))
    fx = _array(scalar, [0.0] * n)
    work = _array(scalar, [0.0] * native.LIB.rm_roots_system_work_len(n))
    out, err = result_type(), native.ABI[suffix][2]()
    common = (
        None,
        n,
        x,
        fx,
        ct.byref(copts),
        work,
        len(work),
        ct.byref(out),
        ct.byref(err),
    )
    callbacks = [_make(suffix, f, n, n, failure)]
    name = "rm_roots_solve_system"
    if jac is not None:
        callbacks.append(_make(suffix, lambda p: _flatten(jac(p), n), n * n, n, failure))
        name += "_with_jacobian"
    status = getattr(native.LIB, name + suffix)(*callbacks, *common)
    if failure:
        raise failure[0]
    _raise_status(status, err, out)
    return SystemRoot(
        tuple(x[i] for i in range(n)),
        tuple(fx[i] for i in range(n)),
        SystemStop(out.stop),
        out.residual,
        out.iterations,
        out.evaluations,
        out.jacobian_evaluations,
        out.condition,
    )


def native_invalid(reason: str) -> Exception:
    """Return the invalid-input error with the given reason."""
    return InvalidInputError(3, reason=reason)


def solve_system(
    f: Callable, x0: Sequence[float], options: SystemOptions | None = None
) -> SystemRoot:
    """Solve F(x) = 0 in f64 with a difference Jacobian; f returns n values or None to refuse."""
    return _run("", f, None, x0, options)


def solve_system_f32(
    f: Callable, x0: Sequence[float], options: SystemOptions | None = None
) -> SystemRoot:
    """Solve F(x) = 0 in f32 with a difference Jacobian."""
    return _run("_f32", f, None, x0, options)


def solve_system_with_jacobian(
    f: Callable,
    jac: Callable,
    x0: Sequence[float],
    options: SystemOptions | None = None,
) -> SystemRoot:
    """Solve F(x) = 0 in f64; jac returns n rows of n values, or n*n values row by row."""
    return _run("", f, jac, x0, options)


def solve_system_with_jacobian_f32(
    f: Callable,
    jac: Callable,
    x0: Sequence[float],
    options: SystemOptions | None = None,
) -> SystemRoot:
    """Solve F(x) = 0 in f32 with the Jacobian of the caller."""
    return _run("_f32", f, jac, x0, options)
