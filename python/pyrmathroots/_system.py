# Copyright (c) 2026 Kevin J. Rice
"""Systems of nonlinear equations over the C library (ctypes)."""

import ctypes as ct
from collections.abc import Callable, Sequence
from dataclasses import dataclass
from enum import IntEnum
from numbers import Real

from . import _native as native
from ._solvers import _raise_status

MAX_UNKNOWNS = 50


class SystemStop(IntEnum):
    """Why a system run ended without an error."""

    RESIDUAL = 1
    STEP = 2
    NO_PROGRESS = 3
    EVALUATION_LIMIT = 4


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


def _types(suffix: str) -> tuple:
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


def _declare() -> None:
    lib = native.LIB
    for suffix, (scalar, options, result, callback) in TYPES.items():
        error = native.ABI[suffix][2]
        defaults = getattr(lib, f"rm_roots_system_options_default{suffix}")
        defaults.argtypes, defaults.restype = [ct.POINTER(options)], ct.c_int32
        head = [ct.c_void_p, ct.c_uint32, ct.POINTER(scalar), ct.POINTER(scalar)]
        tail = [ct.POINTER(options), ct.POINTER(scalar), ct.c_uint32]
        tail += [ct.POINTER(result), ct.POINTER(error)]
        plain = getattr(lib, f"rm_roots_solve_system{suffix}")
        plain.argtypes, plain.restype = [callback, *head, *tail], ct.c_int32
        jac = getattr(lib, f"rm_roots_solve_system_with_jacobian{suffix}")
        jac.argtypes, jac.restype = [callback, callback, *head, *tail], ct.c_int32
    lib.rm_roots_system_work_len.argtypes = [ct.c_uint32]
    lib.rm_roots_system_work_len.restype = ct.c_uint32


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


def _array(scalar: type, values: Sequence[float]) -> object:
    return (scalar * len(values))(*values)


def _run(
    suffix: str,
    f: Callable,
    jac: Callable | None,
    x0: Sequence[float],
    options: SystemOptions | None,
) -> SystemRoot:
    scalar, options_type, result_type, callback_type = TYPES[suffix]
    n = len(x0)
    if not 1 <= n <= MAX_UNKNOWNS:
        raise native_invalid("n must be from 1 to 50")
    options = _defaults(suffix) if options is None else options
    if options.max_evals != ct.c_uint32(options.max_evals).value:
        raise native_invalid("max_evals must fit uint32_t")
    arrays = []
    for given in (options.scale, options.step):
        if given is not None and len(given) != n:
            raise native_invalid("scale and step need n values")
        arrays.append(None if given is None else _array(scalar, list(given)))
    copts = options_type(options.f_tol, options.x_tol, options.max_evals)
    for field, array in zip(("scale", "step"), arrays, strict=True):
        if array is not None:
            setattr(copts, field, ct.cast(array, ct.POINTER(scalar)))
    failure: list[BaseException] = []

    def make(call: Callable, rows: int) -> Callable:
        def callback(x: object, out: object, _ctx: object) -> int:
            if failure:
                return 0
            try:
                values = _floats(call(tuple(x[i] for i in range(n))), rows)  # type: ignore[index]
            except BaseException as error:  # noqa: BLE001 - must not cross the C call
                failure.append(error)
                return 0
            if values is None:
                return 0
            for i, value in enumerate(values):
                out[i] = value  # type: ignore[index]
            return 1

        return callback_type(callback)

    def jacobian(x: tuple[float, ...]) -> object:
        rows = jac(x)  # type: ignore[misc]
        if rows is not None and len(rows) == n and all(hasattr(r, "__len__") for r in rows):
            return [v for r in rows for v in r]
        return rows

    x = _array(scalar, list(x0))
    fx = _array(scalar, [0.0] * n)
    work = _array(scalar, [0.0] * native.LIB.rm_roots_system_work_len(n))
    out, err = result_type(), native.ABI[suffix][2]()
    common = (None, n, x, fx, ct.byref(copts), work, len(work), ct.byref(out), ct.byref(err))
    cf = make(f, n)
    if jac is None:
        status = getattr(native.LIB, f"rm_roots_solve_system{suffix}")(cf, *common)
    else:
        cj = make(jacobian, n * n)
        status = getattr(native.LIB, f"rm_roots_solve_system_with_jacobian{suffix}")(
            cf, cj, *common
        )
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
    from ._solvers import InvalidInputError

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
    f: Callable, jac: Callable, x0: Sequence[float], options: SystemOptions | None = None
) -> SystemRoot:
    """Solve F(x) = 0 in f64; jac returns n rows of n values, or n*n values row by row."""
    return _run("", f, jac, x0, options)


def solve_system_with_jacobian_f32(
    f: Callable, jac: Callable, x0: Sequence[float], options: SystemOptions | None = None
) -> SystemRoot:
    """Solve F(x) = 0 in f32 with the Jacobian of the caller."""
    return _run("_f32", f, jac, x0, options)
